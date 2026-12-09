//! Moderation command parser, local audit log, and outbound safety dispatcher
//! (hard write cooldown + circuit breaker + high-priority moderation queue).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::Utc;
use thiserror::Error;
use tokio::sync::{broadcast, mpsc, watch};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};
use uuid::Uuid;

use crate::browser_bridge::BrowserBridgeHandle;
use crate::protocol::{
    AppEvent, CircuitBreakerState, ModActionKind, ModRecord, OutboundAction,
};

const MAX_CONSECUTIVE_FAILURES: u32 = 3;
const MAX_MOD_LOG_ENTRIES: usize = 500;

/// Parsed moderator chat command (`@user !mute [reason]` or `!mute @user [reason]`, same for `!ban`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedModCommand {
    pub kind: ModActionKind,
    pub target_username: String,
    pub reason: Option<String>,
}

/// Parses both `@user !mute [reason]` and `!mute @user [reason]` (and `!ban`).
/// Single fixed TikTok web mute duration (`Silenciar - LIVE completo`).
#[must_use]
pub fn parse_mod_command(input: &str) -> Option<ParsedModCommand> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    let mut tokens = trimmed.split_whitespace();
    let first = tokens.next()?;
    let second = tokens.next()?;

    let (cmd_token, target_token) = if first.starts_with('@') && second.starts_with('!') {
        (second, first)
    } else if first.starts_with('!') && second.starts_with('@') {
        (first, second)
    } else {
        return None;
    };

    let kind = match cmd_token.to_ascii_lowercase().as_str() {
        "!mute" | "!m" => ModActionKind::Mute,
        "!ban" | "!b" => ModActionKind::Ban,
        _ => return None,
    };

    let target = target_token.trim_start_matches('@').trim();
    if target.is_empty() {
        return None;
    }

    let rest: Vec<&str> = tokens.collect();
    let reason = if rest.is_empty() {
        None
    } else {
        Some(rest.join(" "))
    };

    Some(ParsedModCommand {
        kind,
        target_username: target.to_owned(),
        reason,
    })
}

/// Formats the optional chat announcement for a completed moderation action.
#[must_use]
pub fn format_mod_announcement(
    kind: ModActionKind,
    target_username: &str,
    actor: &str,
    reason: Option<&str>,
    is_streamer: bool,
) -> String {
    let verb = kind.past_tense();
    if is_streamer {
        match reason {
            Some(r) if !r.trim().is_empty() => {
                format!("user @{target_username} {verb} ({})", r.trim())
            }
            _ => format!("user @{target_username} {verb}"),
        }
    } else {
        match reason {
            Some(r) if !r.trim().is_empty() => {
                format!("user @{target_username} {verb} by @{actor}, reason: {}", r.trim())
            }
            _ => format!("user @{target_username} {verb} by @{actor}"),
        }
    }
}

/// Errors produced by the moderation dispatcher.
#[derive(Debug, Error)]
pub enum ModerationError {
    #[error("action queue closed")]
    QueueClosed,
}

/// Thread-safe local log of muted/banned users for quick manual undo visibility.
#[derive(Debug, Clone)]
pub struct ModLog {
    path: PathBuf,
    entries: Arc<Mutex<Vec<ModRecord>>>,
}

impl ModLog {
    /// Loads existing `mod_log.json` if present, or starts empty.
    #[must_use]
    pub fn load_or_empty(path: &Path) -> Self {
        let loaded = std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Vec<ModRecord>>(&raw).ok())
            .unwrap_or_default();
        Self {
            path: path.to_path_buf(),
            entries: Arc::new(Mutex::new(loaded)),
        }
    }

    /// Appends a new record and persists it atomically to disk without blocking Tokio workers.
    pub fn push(&self, record: ModRecord) {
        let snapshot = {
            let Ok(mut guard) = self.entries.lock() else {
                return;
            };
            guard.insert(0, record);
            if guard.len() > MAX_MOD_LOG_ENTRIES {
                guard.truncate(MAX_MOD_LOG_ENTRIES);
            }
            guard.clone()
        };
        if let Ok(json) = serde_json::to_string_pretty(&snapshot) {
            let path = self.path.clone();
            if tokio::runtime::Handle::try_current().is_ok() {
                tokio::task::spawn_blocking(move || {
                    let _ = crate::config::atomic_write(&path, json.as_bytes());
                });
            } else {
                let _ = crate::config::atomic_write(&path, json.as_bytes());
            }
        }
    }

    /// Returns a snapshot copy for the UI.
    #[must_use]
    pub fn snapshot(&self) -> Vec<ModRecord> {
        self.entries
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}

/// Cloneable handle to enqueue outbound writes and inspect/reset the circuit breaker.
#[derive(Clone)]
pub struct ModerationHandle {
    tx: mpsc::Sender<OutboundAction>,
    reset_tx: mpsc::Sender<()>,
    breaker_rx: watch::Receiver<CircuitBreakerState>,
    mod_log: ModLog,
}

impl ModerationHandle {
    /// Enqueues an outbound action (Mute/Ban jump ahead of SendChat).
    pub fn try_enqueue(&self, action: OutboundAction) -> Result<(), ModerationError> {
        self.tx
            .try_send(action)
            .map_err(|_| ModerationError::QueueClosed)
    }

    /// Manually resets an open circuit breaker back to `Closed`.
    pub fn reset_circuit_breaker(&self) {
        let _ = self.reset_tx.try_send(());
    }

    /// Current circuit breaker state without blocking.
    #[must_use]
    pub fn breaker_state(&self) -> CircuitBreakerState {
        self.breaker_rx.borrow().clone()
    }

    /// Access to the local Muted/Banned audit log.
    #[must_use]
    pub fn mod_log(&self) -> &ModLog {
        &self.mod_log
    }
}

/// Spawns the priority-queued, cooldown-gated, circuit-breaker-protected outbound worker.
#[must_use]
pub fn spawn_moderation_worker(
    bridge: BrowserBridgeHandle,
    event_tx: broadcast::Sender<AppEvent>,
    mod_log: ModLog,
    write_cooldown_ms: u64,
    cancel: CancellationToken,
) -> ModerationHandle {
    let (tx, mut rx) = mpsc::channel::<OutboundAction>(64);
    let (reset_tx, mut reset_rx) = mpsc::channel::<()>(4);
    let (breaker_tx, breaker_rx) = watch::channel(CircuitBreakerState::Closed);

    let handle = ModerationHandle {
        tx,
        reset_tx,
        breaker_rx,
        mod_log: mod_log.clone(),
    };

    let cooldown = Duration::from_millis(write_cooldown_ms.max(2000));

    tokio::spawn(async move {
        let mut high_prio: VecDeque<OutboundAction> = VecDeque::new();
        let mut low_prio: VecDeque<OutboundAction> = VecDeque::new();
        let mut last_write: Option<Instant> = None;
        let mut consecutive_failures: u32 = 0;
        let mut breaker_open = false;

        loop {
            // Drain any immediately available actions into priority queues.
            while let Ok(action) = rx.try_recv() {
                if action.is_high_priority() {
                    high_prio.push_back(action);
                } else {
                    low_prio.push_back(action);
                }
            }

            if let Ok(()) = reset_rx.try_recv() {
                breaker_open = false;
                consecutive_failures = 0;
                let _ = breaker_tx.send_replace(CircuitBreakerState::Closed);
                let _ = event_tx.send(AppEvent::SystemNotice {
                    level: "info".to_owned(),
                    message: "Outbound circuit breaker reset manually.".to_owned(),
                });
            }

            let next_action = if breaker_open {
                None
            } else {
                high_prio.pop_front().or_else(|| low_prio.pop_front())
            };

            let Some(action) = next_action else {
                tokio::select! {
                    () = cancel.cancelled() => break,
                    Some(()) = reset_rx.recv() => {
                        breaker_open = false;
                        consecutive_failures = 0;
                        let _ = breaker_tx.send_replace(CircuitBreakerState::Closed);
                    }
                    Some(incoming) = rx.recv() => {
                        if incoming.is_high_priority() {
                            high_prio.push_back(incoming);
                        } else {
                            low_prio.push_back(incoming);
                        }
                    }
                }
                continue;
            };

            // Enforce hard minimum cooldown between outbound writes.
            if let Some(prev) = last_write {
                let elapsed = prev.elapsed();
                if elapsed < cooldown {
                    let wait = cooldown.saturating_sub(elapsed);
                    tokio::select! {
                        () = cancel.cancelled() => break,
                        () = tokio::time::sleep(wait) => {}
                    }
                }
            }

            last_write = Some(Instant::now());
            let result = bridge.execute_action(&action).await;

            match &result {
                Ok(()) => {
                    consecutive_failures = 0;
                    info!(?action, "Outbound TikTok action succeeded");
                }
                Err(err) => {
                    consecutive_failures = consecutive_failures.saturating_add(1);
                    warn!(error = %err, consecutive_failures, "Outbound TikTok action failed");
                    if matches!(&action, OutboundAction::SendChat { .. }) {
                        let _ = event_tx.send(AppEvent::SystemNotice {
                            level: "error".to_owned(),
                            message: format!("TikTok chat message failed: {err}"),
                        });
                    }
                    if consecutive_failures >= MAX_CONSECUTIVE_FAILURES || err.is_safety_trip() {
                        breaker_open = true;
                        let reason = err.to_string();
                        let _ = breaker_tx.send_replace(CircuitBreakerState::Open {
                            reason: reason.clone(),
                        });
                        let _ = event_tx.send(AppEvent::SystemNotice {
                            level: "error".to_owned(),
                            message: format!(
                                "Circuit breaker OPEN (protecting account): {reason}"
                            ),
                        });
                    }
                }
            }

            if let OutboundAction::Mod {
                kind,
                target_username,
                target_nickname,
                actor,
                reason,
                announce_in_chat,
            } = action
            {
                let succeeded = result.is_ok();
                let err_str = result.err().map(|e| e.to_string());
                let record = ModRecord {
                    id: Uuid::now_v7().to_string(),
                    action: kind,
                    target_user_id: String::new(),
                    target_username: target_username.clone(),
                    target_nickname: target_nickname.unwrap_or_else(|| target_username.clone()),
                    actor: actor.clone(),
                    reason: reason.clone(),
                    timestamp: Utc::now(),
                    succeeded,
                    error: err_str,
                };
                mod_log.push(record.clone());
                let _ = event_tx.send(AppEvent::ModAction(Box::new(record)));

                if succeeded && announce_in_chat {
                    let is_streamer = actor == "streamer";
                    let msg = format_mod_announcement(
                        kind,
                        &target_username,
                        &actor,
                        reason.as_deref(),
                        is_streamer,
                    );
                    low_prio.push_back(OutboundAction::SendChat { text: msg });
                }
            }
        }
    });

    handle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_mod_command_supports_both_orders() {
        let a = parse_mod_command("@troll123 !mute spamming links");
        assert_eq!(
            a,
            Some(ParsedModCommand {
                kind: ModActionKind::Mute,
                target_username: "troll123".to_owned(),
                reason: Some("spamming links".to_owned()),
            })
        );

        let b = parse_mod_command("!ban @troll123");
        assert_eq!(
            b,
            Some(ParsedModCommand {
                kind: ModActionKind::Ban,
                target_username: "troll123".to_owned(),
                reason: None,
            })
        );
    }

    #[test]
    fn parse_mod_command_rejects_normal_chat() {
        assert_eq!(parse_mod_command("hello everyone"), None);
        assert_eq!(parse_mod_command("!rola daft punk"), None);
    }
}
