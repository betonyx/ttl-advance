//! Supervised read-only TikTok Live Python bridge (Phase 1.25).
//! Spawns `scripts/tiktok_bridge.py` (`TikTokLive >= 7.0.0`) with zero cookies,
//! passing handle strictly via env var.
//! Runs 100% independently of the Low-RAM Browser Bridge.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use chrono::Utc;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{broadcast, mpsc, watch};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};
use uuid::Uuid;

use crate::protocol::{AppEvent, ChatMessage, GiftEvent, IngestStatus};

const MAX_RECONNECT_ATTEMPTS: u32 = 5;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum BridgeLine {
    Status {
        connected: bool,
        #[serde(default)]
        room_id: String,
        #[serde(default)]
        code: String,
        #[serde(default)]
        text: String,
    },
    Comment {
        #[serde(default)]
        msg_id: String,
        #[serde(default)]
        user_id: String,
        username: String,
        #[serde(default)]
        nickname: String,
        #[serde(default)]
        is_moderator: bool,
        text: String,
    },
    Gift {
        #[serde(default)]
        user_id: String,
        username: String,
        #[serde(default)]
        nickname: String,
        gift: String,
        #[serde(default)]
        coins: u64,
        #[serde(default)]
        repeat_count: u64,
    },
    Follow {
        #[serde(default)]
        user_id: String,
        username: String,
        #[serde(default)]
        nickname: String,
    },
    Like {
        #[serde(default)]
        user_id: String,
        username: String,
        #[serde(default)]
        count: u64,
        #[serde(default)]
        total: u64,
    },
    Join {
        #[serde(default)]
        user_id: String,
        username: String,
        #[serde(default)]
        nickname: String,
    },
    Viewers {
        count: u64,
    },
}

/// Control commands sent from UI to the read-only ingest supervisor.
#[derive(Debug, Clone)]
pub enum IngestCommand {
    Connect(String),
    Disconnect,
}

/// Cloneable handle to control and observe the read-only TikTok ingest worker.
#[derive(Clone)]
pub struct IngestHandle {
    cmd_tx: mpsc::Sender<IngestCommand>,
    status_rx: watch::Receiver<IngestStatus>,
}

impl IngestHandle {
    /// Starts connecting to `@handle` in read-only mode via the Python bridge.
    pub fn connect(&self, handle: String) {
        let clean = handle.trim().trim_start_matches('@').to_owned();
        if !clean.is_empty() {
            let _ = self.cmd_tx.try_send(IngestCommand::Connect(clean));
        }
    }

    /// Disconnects the active ingest session and terminates the Python subprocess.
    pub fn disconnect(&self) {
        let _ = self.cmd_tx.try_send(IngestCommand::Disconnect);
    }

    /// Current ingest status without blocking.
    #[must_use]
    pub fn status(&self) -> IngestStatus {
        self.status_rx.borrow().clone()
    }
}

/// Spawns the read-only TikTok Live ingest supervisor.
#[must_use]
pub fn spawn_tiktok_ingest(
    event_tx: broadcast::Sender<AppEvent>,
    cancel: CancellationToken,
) -> IngestHandle {
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<IngestCommand>(8);
    let (status_tx, status_rx) = watch::channel(IngestStatus::Disconnected);

    tokio::spawn(async move {
        let mut active_cancel: Option<CancellationToken> = None;

        loop {
            tokio::select! {
                () = cancel.cancelled() => {
                    if let Some(c) = active_cancel.take() {
                        c.cancel();
                    }
                    break;
                }
                Some(cmd) = cmd_rx.recv() => {
                    if let Some(c) = active_cancel.take() {
                        c.cancel();
                    }
                    match cmd {
                        IngestCommand::Disconnect => {
                            let _ = status_tx.send_replace(IngestStatus::Disconnected);
                        }
                        IngestCommand::Connect(handle) => {
                            let child = cancel.child_token();
                            active_cancel = Some(child.clone());
                            let tx = event_tx.clone();
                            let st = status_tx.clone();
                            tokio::spawn(async move {
                                run_python_bridge_supervisor(handle, tx, st, child).await;
                            });
                        }
                    }
                }
            }
        }
    });

    IngestHandle { cmd_tx, status_rx }
}

fn resolve_bridge_script() -> PathBuf {
    let cwd = PathBuf::from("scripts").join("tiktok_bridge.py");
    if cwd.is_file() {
        return cwd;
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let sibling = dir.join("scripts").join("tiktok_bridge.py");
        if sibling.is_file() {
            return sibling;
        }
    }
    cwd
}

async fn run_python_bridge_supervisor(
    handle: String,
    event_tx: broadcast::Sender<AppEvent>,
    status_tx: watch::Sender<IngestStatus>,
    cancel: CancellationToken,
) {
    let script_path = resolve_bridge_script();
    if !script_path.is_file() {
        let msg = format!("Python bridge script not found at {}", script_path.display());
        warn!("{msg}");
        let _ = status_tx.send_replace(IngestStatus::Error {
            message: msg.clone(),
        });
        let _ = event_tx.send(AppEvent::SystemNotice {
            level: "error".to_owned(),
            message: msg,
        });
        return;
    }

    let mut attempts: u32 = 0;

    while !cancel.is_cancelled() {
        attempts = attempts.saturating_add(1);
        if attempts > MAX_RECONNECT_ATTEMPTS {
            let msg = format!(
                "Python bridge stopped after {MAX_RECONNECT_ATTEMPTS} crashes for @{handle}."
            );
            warn!("{msg}");
            let _ = status_tx.send_replace(IngestStatus::Error {
                message: msg.clone(),
            });
            let _ = event_tx.send(AppEvent::SystemNotice {
                level: "warn".to_owned(),
                message: msg,
            });
            break;
        }

        let _ = status_tx.send_replace(IngestStatus::Connecting {
            handle: handle.clone(),
        });

        let spawned = spawn_python_process(&script_path, &handle);
        let mut child = match spawned {
            Ok(c) => c,
            Err(err) => {
                let msg = format!("Failed to start Python (`python`/`py`): {err}");
                warn!("{msg}");
                let _ = status_tx.send_replace(IngestStatus::Error {
                    message: msg.clone(),
                });
                let _ = event_tx.send(AppEvent::SystemNotice {
                    level: "error".to_owned(),
                    message: msg,
                });
                break;
            }
        };

        info!(handle = %handle, script = %script_path.display(), "Spawned read-only Python TikTokLive bridge");

        let Some(stdout) = child.stdout.take() else {
            break;
        };
        let mut lines = BufReader::new(stdout).lines();
        let mut fatal_missing_deps = false;

        loop {
            tokio::select! {
                () = cancel.cancelled() => {
                    let _ = child.kill().await;
                    return;
                }
                line_res = lines.next_line() => {
                    match line_res {
                        Ok(Some(line)) => {
                            if handle_bridge_line(
                                &line,
                                &handle,
                                &event_tx,
                                &status_tx,
                                &mut attempts,
                                &mut fatal_missing_deps,
                            ) {
                                break;
                            }
                        }
                        Ok(None) | Err(_) => break,
                    }
                }
            }
        }

        let exit_code = child.wait().await.ok().and_then(|s| s.code());
        if fatal_missing_deps || exit_code == Some(2) {
            break;
        }

        tokio::select! {
            () = cancel.cancelled() => break,
            () = tokio::time::sleep(Duration::from_secs(3)) => {}
        }
    }
}

fn spawn_python_process(
    script_path: &Path,
    handle: &str,
) -> std::io::Result<tokio::process::Child> {
    let candidates = ["python", "py"];
    let mut last_err = None;

    for bin in candidates {
        let mut cmd = Command::new(bin);
        cmd.arg("-u")
            .arg(script_path)
            .env("TTL_BRIDGE_USERNAME", handle)
            .env("PYTHONUTF8", "1")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        match cmd.spawn() {
            Ok(child) => return Ok(child),
            Err(err) => last_err = Some(err),
        }
    }

    Err(last_err.unwrap_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "python not found in PATH")
    }))
}

/// Returns `true` if the supervisor should immediately stop retrying.
fn handle_bridge_line(
    raw: &str,
    handle: &str,
    event_tx: &broadcast::Sender<AppEvent>,
    status_tx: &watch::Sender<IngestStatus>,
    attempts: &mut u32,
    fatal_missing_deps: &mut bool,
) -> bool {
    let Ok(parsed) = serde_json::from_str::<BridgeLine>(raw.trim()) else {
        return false;
    };

    match parsed {
        BridgeLine::Status {
            connected,
            room_id,
            code,
            text,
        } => {
            if code == "MISSING_DEPS" {
                *fatal_missing_deps = true;
                let _ = status_tx.send_replace(IngestStatus::Error {
                    message: text.clone(),
                });
                let _ = event_tx.send(AppEvent::SystemNotice {
                    level: "error".to_owned(),
                    message: text,
                });
                return true;
            }
            if connected {
                *attempts = 0;
                info!(handle = %handle, room_id = %room_id, "Python bridge connected");
                let _ = status_tx.send_replace(IngestStatus::Connected {
                    handle: handle.to_owned(),
                    room_id,
                });
            } else if code == "DEVICE_BLOCKED" || code == "ERROR" {
                warn!(code = %code, message = %text, "Python bridge warning");
                let _ = status_tx.send_replace(IngestStatus::Error {
                    message: text.clone(),
                });
                let _ = event_tx.send(AppEvent::SystemNotice {
                    level: "warn".to_owned(),
                    message: text,
                });
            } else {
                let _ = status_tx.send_replace(IngestStatus::Connecting {
                    handle: handle.to_owned(),
                });
            }
        }
        BridgeLine::Comment {
            msg_id,
            user_id,
            username,
            nickname,
            is_moderator,
            text,
        } => {
            let id = if msg_id.is_empty() {
                Uuid::now_v7().to_string()
            } else {
                msg_id
            };
            let nick = if nickname.is_empty() {
                username.clone()
            } else {
                nickname
            };
            let _ = event_tx.send(AppEvent::Chat(Box::new(ChatMessage {
                id,
                user_id,
                username,
                nickname: nick,
                text,
                is_moderator,
                timestamp: Utc::now(),
                simulated: false,
            })));
        }
        BridgeLine::Gift {
            user_id,
            username,
            nickname,
            gift,
            coins,
            repeat_count,
        } => {
            let nick = if nickname.is_empty() {
                username.clone()
            } else {
                nickname
            };
            let _ = event_tx.send(AppEvent::Gift(Box::new(GiftEvent {
                user_id,
                username,
                nickname: nick,
                gift_name: gift,
                coins: coins.max(1),
                repeat_count: repeat_count.max(1),
                timestamp: Utc::now(),
                simulated: false,
            })));
        }
        BridgeLine::Follow {
            user_id,
            username,
            nickname,
        } => {
            let nick = if nickname.is_empty() {
                username.clone()
            } else {
                nickname
            };
            let _ = event_tx.send(AppEvent::Follow {
                user_id,
                username,
                nickname: nick,
                simulated: false,
            });
        }
        BridgeLine::Like {
            user_id,
            username,
            count,
            total,
        } => {
            let _ = event_tx.send(AppEvent::Like {
                user_id,
                username,
                count: count.max(1),
                total,
                simulated: false,
            });
        }
        BridgeLine::Join {
            user_id,
            username,
            nickname,
        } => {
            let nick = if nickname.is_empty() {
                username.clone()
            } else {
                nickname
            };
            let _ = event_tx.send(AppEvent::Join {
                user_id,
                username,
                nickname: nick,
            });
        }
        BridgeLine::Viewers { count } => {
            let _ = event_tx.send(AppEvent::ViewerCount { count });
        }
    }

    false
}
