//! OBS-Audio TTS Router (zero virtual audio devices) + Live Buddies command detector.
//! Supports instant hard-kill panic mute (`AppEvent::TtsAbort`) and external AI Voice addons.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;

use crate::config::TtsConfig;
use crate::protocol::AppEvent;

/// Cloneable handle to update TTS settings live or trigger a test speech event.
#[derive(Clone)]
pub struct TtsHandle {
    config: Arc<RwLock<TtsConfig>>,
    event_tx: broadcast::Sender<AppEvent>,
}

impl TtsHandle {
    pub fn update_config(&self, cfg: TtsConfig) {
        if let Ok(mut g) = self.config.write() {
            *g = cfg;
        }
    }

    pub fn speak_now(&self, text: String, audio_url: Option<String>) -> bool {
        let cfg = self.config.read().map(|g| g.clone()).unwrap_or_default();
        if !cfg.enabled { return false; }
        self.event_tx.send(AppEvent::TtsSpeak {
            text,
            voice: cfg.voice,
            rate: cfg.rate,
            volume: cfg.volume,
            audio_url,
        }).is_ok()
    }

    pub fn panic_abort(&self) {
        let _ = self.event_tx.send(AppEvent::TtsAbort);
    }
}

/// Spawns the TTS filter + Live Buddies command router.
#[must_use]
pub fn spawn_tts_router(
    initial: TtsConfig,
    event_tx: broadcast::Sender<AppEvent>,
    cancel: CancellationToken,
) -> TtsHandle {
    let config = Arc::new(RwLock::new(initial));
    let handle = TtsHandle {
        config: Arc::clone(&config),
        event_tx: event_tx.clone(),
    };

    let mut rx = event_tx.subscribe();
    tokio::spawn(async move {
        let mut user_cooldowns: HashMap<String, Instant> = HashMap::new();

        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                res = rx.recv() => {
                    let ev = match res {
                        Ok(ev) => ev,
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => break,
                    };
                    match ev {
                        AppEvent::Chat(chat) => {
                            // Live Buddies commands (!jump, !dance)
                            let first = chat.text.split_whitespace().next().unwrap_or("");
                            if first.eq_ignore_ascii_case("!jump") {
                                let _ = event_tx.send(AppEvent::BuddyAction {
                                    username: chat.username.clone(),
                                    action: "jump".to_owned(),
                                });
                            } else if first.eq_ignore_ascii_case("!dance") {
                                let _ = event_tx.send(AppEvent::BuddyAction {
                                    username: chat.username.clone(),
                                    action: "dance".to_owned(),
                                });
                            }

                            // TTS filter
                            let cfg = match config.read() {
                                Ok(g) => g.clone(),
                                Err(_) => continue,
                            };
                            if !cfg.enabled {
                                continue;
                            }
                            let Some(body) = extract_tts_text(&chat.text, &cfg) else {
                                continue;
                            };

                            let now = Instant::now();
                            let cd = Duration::from_secs(cfg.cooldown_secs);
                            if let Some(prev) = user_cooldowns.get(&chat.username)
                                && now.saturating_duration_since(*prev) < cd
                            {
                                continue;
                            }
                            if user_cooldowns.len() > 500 {
                                user_cooldowns.retain(|_, ts| now.saturating_duration_since(*ts) < cd);
                            }
                            user_cooldowns.insert(chat.username.clone(), now);

                            let spoken = if cfg.read_username {
                                format!("{} says: {body}", chat.nickname)
                            } else {
                                body
                            };
                            let _ = event_tx.send(AppEvent::TtsSpeak {
                                text: spoken,
                                voice: cfg.voice,
                                rate: cfg.rate,
                                volume: cfg.volume,
                                audio_url: None,
                            });
                        }
                        AppEvent::Gift(gift) => {
                            let cfg = match config.read() {
                                Ok(g) => g.clone(),
                                Err(_) => continue,
                            };
                            let total = gift.coins.saturating_mul(gift.repeat_count.max(1));
                            if cfg.enabled && cfg.read_gifts && total >= cfg.min_gift_coins {
                                let spoken = format!(
                                    "Thank you {} for {} {}",
                                    gift.nickname, gift.repeat_count, gift.gift_name
                                );
                                let _ = event_tx.send(AppEvent::TtsSpeak {
                                    text: spoken,
                                    voice: cfg.voice,
                                    rate: cfg.rate,
                                    volume: cfg.volume,
                                    audio_url: None,
                                });
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    });

    handle
}

fn extract_tts_text(raw: &str, cfg: &TtsConfig) -> Option<String> {
    let trimmed = raw.trim();
    let content = if cfg.require_command {
        let prefix = cfg.command.trim();
        let rest = trimmed.strip_prefix(prefix)?;
        rest.trim()
    } else {
        if trimmed.starts_with('!') || trimmed.starts_with('/') {
            return None;
        }
        trimmed
    };

    // Strip URLs and clamp length safely
    let cleaned: String = content
        .split_whitespace()
        .filter(|w| !w.starts_with("http://") && !w.starts_with("https://"))
        .collect::<Vec<_>>()
        .join(" ");

    let final_txt: String = cleaned.chars().take(cfg.max_chars.max(20)).collect();
    if final_txt.is_empty() {
        None
    } else {
        Some(final_txt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_tts_strips_urls_and_enforces_command() {
        let cfg = TtsConfig {
            require_command: true,
            command: "!tts".to_owned(),
            max_chars: 40,
            ..TtsConfig::default()
        };
        assert_eq!(extract_tts_text("hello world", &cfg), None);
        assert_eq!(
            extract_tts_text("!tts check https://evil.example now", &cfg),
            Some("check now".to_owned())
        );
    }
}
