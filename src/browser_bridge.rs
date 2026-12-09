//! Loopback-only (`127.0.0.1`) WebSocket server for the Low-RAM MV3 Browser Bridge
//! extension (`extension/`). Strictly handles outbound writes (`SendChat`, `Mute`, `Ban`).
//! If the browser tab disconnects or dies, all read-only features keep running uninterrupted.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot, watch};
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::protocol::{BridgeStatus, ModActionKind, OutboundAction};

const ACTION_TIMEOUT: Duration = Duration::from_secs(12);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(15);

/// Errors returned by the Browser Bridge transport.
#[derive(Debug, Error)]
pub enum BridgeError {
    #[error("browser bridge extension is not connected")]
    NotConnected,
    #[error("live tab connected but chat composer is not ready")]
    NotReady,
    #[error("browser bridge action timed out")]
    Timeout,
    #[error("TikTok safety/rate-limit detected: {0}")]
    SafetyBlocked(String),
    #[error("browser bridge error: {0}")]
    Transport(String),
}

impl BridgeError {
    /// Returns `true` if this error should immediately trip the outbound circuit breaker.
    #[must_use]
    pub fn is_safety_trip(&self) -> bool {
        matches!(self, Self::SafetyBlocked(_))
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerMsg {
    Ping,
    SendChat {
        id: String,
        text: String,
    },
    ModAction {
        id: String,
        action: ModActionKind,
        target_user: String,
        target_nickname: Option<String>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientMsg {
    Hello {
        ready: bool,
        page_url: Option<String>,
    },
    Pong,
    ActionResult {
        id: String,
        ok: bool,
        error: Option<String>,
        safety_blocked: Option<bool>,
    },
}

struct PendingCmd {
    msg: ServerMsg,
    reply_tx: oneshot::Sender<Result<(), BridgeError>>,
}

struct ActiveClient {
    conn_id: Uuid,
    ready: bool,
    cmd_tx: mpsc::Sender<PendingCmd>,
    cancel: CancellationToken,
}

struct Shared {
    port: u16,
    token: String,
    active: RwLock<Option<ActiveClient>>,
    status_tx: watch::Sender<BridgeStatus>,
}

/// Cloneable handle to the loopback Low-RAM Browser Bridge server.
#[derive(Clone)]
pub struct BrowserBridgeHandle {
    shared: Arc<Shared>,
}

impl BrowserBridgeHandle {
    /// Returns the current bridge status snapshot without blocking.
    #[must_use]
    pub fn status(&self) -> BridgeStatus {
        self.shared.status_tx.borrow().clone()
    }

    /// Builds the auto-pairing URL for `www.tiktok.com/@<handle>/live`.
    #[must_use]
    pub fn pairing_url(&self, handle: &str) -> String {
        let clean = handle.trim().trim_start_matches('@');
        format!(
            "https://www.tiktok.com/@{clean}/live#ttl_port={}&ttl_token={}",
            self.shared.port, self.shared.token
        )
    }

    /// Dispatches one outbound action to the connected MV3 extension.
    pub async fn execute_action(&self, action: &OutboundAction) -> Result<(), BridgeError> {
        let id = Uuid::now_v7().to_string();
        let msg = match action {
            OutboundAction::SendChat { text } => ServerMsg::SendChat {
                id,
                text: text.clone(),
            },
            OutboundAction::Mod {
                kind,
                target_username,
                target_nickname,
                ..
            } => ServerMsg::ModAction {
                id,
                action: *kind,
                target_user: target_username.trim_start_matches('@').to_owned(),
                target_nickname: target_nickname.clone(),
            },
        };

        let cmd_tx = {
            let guard = self
                .shared
                .active
                .read()
                .map_err(|_| BridgeError::Transport("bridge state lock poisoned".to_owned()))?;
            match guard.as_ref() {
                Some(slot) if slot.ready => slot.cmd_tx.clone(),
                Some(_) => return Err(BridgeError::NotReady),
                None => return Err(BridgeError::NotConnected),
            }
        };

        let (reply_tx, reply_rx) = oneshot::channel();
        cmd_tx
            .send(PendingCmd { msg, reply_tx })
            .await
            .map_err(|_| BridgeError::NotConnected)?;

        match tokio::time::timeout(ACTION_TIMEOUT, reply_rx).await {
            Ok(Ok(res)) => res,
            Ok(Err(_)) => Err(BridgeError::Transport(
                "extension disconnected before action_result".to_owned(),
            )),
            Err(_) => Err(BridgeError::Timeout),
        }
    }
}

/// Starts the loopback-only Browser Bridge WebSocket server on `127.0.0.1:<port>`.
pub async fn start_browser_bridge(
    port: u16,
    cancel: CancellationToken,
) -> Result<BrowserBridgeHandle, std::io::Error> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let listener = TcpListener::bind(addr).await?;
    let actual_port = listener.local_addr()?.port();

    let mut raw_token = [0u8; 32];
    rand::rng().fill_bytes(&mut raw_token);
    let token = hex_encode(&raw_token);

    let (status_tx, _) = watch::channel(BridgeStatus {
        connected: false,
        ready: false,
        port: actual_port,
        page_url: None,
    });

    let shared = Arc::new(Shared {
        port: actual_port,
        token,
        active: RwLock::new(None),
        status_tx,
    });

    let server_shared = Arc::clone(&shared);
    tokio::spawn(async move {
        info!(port = actual_port, "Browser Bridge listening on 127.0.0.1");
        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                res = listener.accept() => {
                    match res {
                        Ok((stream, peer)) => {
                            let s = Arc::clone(&server_shared);
                            let c = cancel.child_token();
                            tokio::spawn(async move {
                                handle_connection(stream, peer, s, c).await;
                            });
                        }
                        Err(err) => {
                            warn!(error = %err, "Browser Bridge accept error");
                        }
                    }
                }
            }
        }
    });

    Ok(BrowserBridgeHandle { shared })
}

async fn handle_connection(
    stream: TcpStream,
    peer: SocketAddr,
    shared: Arc<Shared>,
    cancel: CancellationToken,
) {
    let expected_token = shared.token.clone();
    let callback = move |req: &Request, resp: Response| -> Result<Response, ErrorResponse> {
        let uri = req.uri();
        if uri.path() != "/bridge" {
            return Err(reject(StatusCode::NOT_FOUND));
        }
        let provided = uri
            .query()
            .and_then(|q| {
                q.split('&')
                    .filter_map(|pair| pair.split_once('='))
                    .find(|(k, _)| *k == "token")
                    .map(|(_, v)| v)
            })
            .unwrap_or("");
        if !constant_time_eq(provided.as_bytes(), expected_token.as_bytes()) {
            return Err(reject(StatusCode::UNAUTHORIZED));
        }
        Ok(resp)
    };

    let Ok(ws) = accept_hdr_async(stream, callback).await else {
        debug!(%peer, "Rejected unauthorized Browser Bridge upgrade");
        return;
    };

    let (cmd_tx, mut cmd_rx) = mpsc::channel::<PendingCmd>(32);
    let slot_cancel = cancel.child_token();
    let conn_id = Uuid::now_v7();
    {
        if let Ok(mut guard) = shared.active.write() {
            if let Some(prev) = guard.take() {
                prev.cancel.cancel();
            }
            *guard = Some(ActiveClient {
                conn_id,
                ready: false,
                cmd_tx,
                cancel: slot_cancel.clone(),
            });
        }
    }
    let _ = shared.status_tx.send_replace(BridgeStatus {
        connected: true,
        ready: false,
        port: shared.port,
        page_url: None,
    });
    info!(%peer, "Browser Bridge extension connected");

    let (mut ws_tx, mut ws_rx) = ws.split();
    let mut pending: HashMap<String, oneshot::Sender<Result<(), BridgeError>>> = HashMap::new();
    let mut heartbeat = tokio::time::interval(HEARTBEAT_INTERVAL);

    loop {
        tokio::select! {
            () = slot_cancel.cancelled() => break,
            _ = heartbeat.tick() => {
                if let Ok(text) = serde_json::to_string(&ServerMsg::Ping)
                    && ws_tx.send(WsMessage::Text(text.into())).await.is_err()
                {
                    break;
                }
            }
            Some(cmd) = cmd_rx.recv() => {
                let req_id = match &cmd.msg {
                    ServerMsg::SendChat { id, .. } | ServerMsg::ModAction { id, .. } => id.clone(),
                    ServerMsg::Ping => continue,
                };
                match serde_json::to_string(&cmd.msg) {
                    Ok(json) => {
                        pending.insert(req_id.clone(), cmd.reply_tx);
                        if ws_tx.send(WsMessage::Text(json.into())).await.is_err() {
                            if let Some(tx) = pending.remove(&req_id) {
                                let _ = tx.send(Err(BridgeError::NotConnected));
                            }
                            break;
                        }
                    }
                    Err(err) => {
                        let _ = cmd.reply_tx.send(Err(BridgeError::Transport(err.to_string())));
                    }
                }
            }
            frame = ws_rx.next() => {
                let Some(Ok(msg)) = frame else { break };
                let WsMessage::Text(txt) = msg else { continue };
                let Ok(parsed) = serde_json::from_str::<ClientMsg>(&txt) else { continue };
                match parsed {
                    ClientMsg::Hello { ready, page_url } => {
                        if let Ok(mut guard) = shared.active.write()
                            && let Some(slot) = guard.as_mut()
                        {
                            slot.ready = ready;
                        }
                        let _ = shared.status_tx.send_replace(BridgeStatus {
                            connected: true,
                            ready,
                            port: shared.port,
                            page_url,
                        });
                    }
                    ClientMsg::Pong => {}
                    ClientMsg::ActionResult { id, ok, error, safety_blocked } => {
                        if let Some(reply_tx) = pending.remove(&id) {
                            let res = if ok {
                                Ok(())
                            } else if safety_blocked.unwrap_or(false) {
                                Err(BridgeError::SafetyBlocked(
                                    error.unwrap_or_else(|| "captcha or rate-limit".to_owned()),
                                ))
                            } else {
                                Err(BridgeError::Transport(
                                    error.unwrap_or_else(|| "unknown extension error".to_owned()),
                                ))
                            };
                            let _ = reply_tx.send(res);
                        }
                    }
                }
            }
        }
    }

    for (_, reply_tx) in pending.drain() {
        let _ = reply_tx.send(Err(BridgeError::NotConnected));
    }
    let cleared_active = if let Ok(mut guard) = shared.active.write() {
        if guard.as_ref().is_some_and(|c| c.conn_id == conn_id) {
            *guard = None;
            true
        } else {
            false
        }
    } else {
        false
    };
    if cleared_active {
        let _ = shared.status_tx.send_replace(BridgeStatus {
            connected: false,
            ready: false,
            port: shared.port,
            page_url: None,
        });
    }
    info!(%peer, "Browser Bridge extension disconnected");
}

fn reject(code: StatusCode) -> ErrorResponse {
    let mut resp = ErrorResponse::new(None);
    *resp.status_mut() = code;
    resp
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
