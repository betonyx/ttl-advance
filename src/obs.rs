//! Lightweight async `obs-websocket` v5 client with SHA-256 auth,
//! 1 Hz telemetry polling, and stream/scene control.

use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::sync::{broadcast, mpsc, watch};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};
use uuid::Uuid;

use crate::config::ObsConfig;
use crate::protocol::{AppEvent, ObsTelemetry};

/// Commands sent from UI or Control API to the OBS client.
#[derive(Debug, Clone)]
pub enum ObsCommand {
    Connect(ObsConfig),
    Disconnect,
    StartStream,
    StopStream,
    SetScene(String),
    ToggleMicMute(String),
    SetMicSource(String),
}

/// Cloneable handle to control and inspect OBS Studio.
#[derive(Clone)]
pub struct ObsHandle {
    cmd_tx: mpsc::Sender<ObsCommand>,
    telemetry_rx: watch::Receiver<ObsTelemetry>,
}

impl ObsHandle {
    pub fn connect(&self, cfg: ObsConfig) {
        let _ = self.cmd_tx.try_send(ObsCommand::Connect(cfg));
    }

    pub fn disconnect(&self) {
        let _ = self.cmd_tx.try_send(ObsCommand::Disconnect);
    }

    pub fn start_stream(&self) {
        let _ = self.cmd_tx.try_send(ObsCommand::StartStream);
    }

    pub fn stop_stream(&self) {
        let _ = self.cmd_tx.try_send(ObsCommand::StopStream);
    }

    pub fn set_scene(&self, scene: String) {
        let _ = self.cmd_tx.try_send(ObsCommand::SetScene(scene));
    }

    pub fn toggle_mic_mute(&self, source_name: String) {
        let _ = self.cmd_tx.try_send(ObsCommand::ToggleMicMute(source_name));
    }

    pub fn set_mic_source(&self, source_name: String) {
        let _ = self.cmd_tx.try_send(ObsCommand::SetMicSource(source_name));
    }

    #[must_use]
    pub fn telemetry(&self) -> ObsTelemetry {
        self.telemetry_rx.borrow().clone()
    }
}

/// Spawns the OBS WebSocket v5 supervisor task.
#[must_use]
pub fn spawn_obs_client(
    event_tx: broadcast::Sender<AppEvent>,
    cancel: CancellationToken,
) -> ObsHandle {
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<ObsCommand>(16);
    let (telemetry_tx, telemetry_rx) = watch::channel(ObsTelemetry::default());

    tokio::spawn(async move {
        let mut active_cancel: Option<CancellationToken> = None;
        let mut active_req_tx: Option<mpsc::Sender<ObsCommand>> = None;

        loop {
            tokio::select! {
                () = cancel.cancelled() => {
                    if let Some(c) = active_cancel.take() {
                        c.cancel();
                    }
                    break;
                }
                Some(cmd) = cmd_rx.recv() => {
                    match cmd {
                        ObsCommand::Connect(cfg) => {
                            if let Some(c) = active_cancel.take() {
                                c.cancel();
                            }
                            let child = cancel.child_token();
                            let (rtx, rrx) = mpsc::channel(16);
                            active_cancel = Some(child.clone());
                            active_req_tx = Some(rtx);
                            let etx = event_tx.clone();
                            let ttx = telemetry_tx.clone();
                            tokio::spawn(async move {
                                run_obs_session(cfg, rrx, ttx, etx, child).await;
                            });
                        }
                        ObsCommand::Disconnect => {
                            if let Some(c) = active_cancel.take() {
                                c.cancel();
                            }
                            active_req_tx = None;
                            let _ = telemetry_tx.send_replace(ObsTelemetry::default());
                        }
                        other => {
                            if let Some(rtx) = &active_req_tx {
                                let _ = rtx.try_send(other);
                            }
                        }
                    }
                }
            }
        }
    });

    ObsHandle {
        cmd_tx,
        telemetry_rx,
    }
}

async fn run_obs_session(
    cfg: ObsConfig,
    mut req_rx: mpsc::Receiver<ObsCommand>,
    telemetry_tx: watch::Sender<ObsTelemetry>,
    event_tx: broadcast::Sender<AppEvent>,
    cancel: CancellationToken,
) {
    let url = format!("ws://{}:{}", cfg.host.trim(), cfg.port);
    let ws = match connect_async(&url).await {
        Ok((stream, _)) => stream,
        Err(err) => {
            warn!(error = %err, %url, "OBS WebSocket connection failed");
            let snap = ObsTelemetry {
                last_error: Some(err.to_string()),
                ..ObsTelemetry::default()
            };
            let _ = telemetry_tx.send_replace(snap);
            return;
        }
    };

    let (mut ws_tx, mut ws_rx) = ws.split();

    // 1. Wait for Op 0 Hello
    let Some(Ok(WsMessage::Text(hello_txt))) = ws_rx.next().await else {
        return;
    };
    let Ok(hello) = serde_json::from_str::<Value>(&hello_txt) else {
        return;
    };
    let mut identify_data = json!({ "rpcVersion": 1 });
    if let (Some(challenge), Some(salt)) = (
        hello.pointer("/d/authentication/challenge").and_then(Value::as_str),
        hello.pointer("/d/authentication/salt").and_then(Value::as_str),
    ) {
        let auth = compute_auth(&cfg.password, salt, challenge);
        identify_data["authentication"] = Value::String(auth);
    }

    let identify = json!({ "op": 1, "d": identify_data });
    if ws_tx.send(WsMessage::Text(identify.to_string().into())).await.is_err() {
        return;
    }

    // 2. Wait for Op 2 Identified
    let Some(Ok(WsMessage::Text(id_txt))) = ws_rx.next().await else {
        return;
    };
    let Ok(id_val) = serde_json::from_str::<Value>(&id_txt) else {
        return;
    };
    if id_val.get("op").and_then(Value::as_u64) != Some(2) {
        let snap = ObsTelemetry {
            last_error: Some("OBS authentication failed".to_owned()),
            ..ObsTelemetry::default()
        };
        let _ = telemetry_tx.send_replace(snap);
        return;
    }

    info!(%url, "Connected to OBS WebSocket v5");
    let mut state = ObsTelemetry {
        connected: true,
        ..ObsTelemetry::default()
    };
    let _ = telemetry_tx.send_replace(state.clone());

    // Fetch initial scene list, audio inputs, and mic mute state
    let mut mic_source = cfg.mic_source.clone();
    let _ = send_obs_request(&mut ws_tx, "GetSceneList", None).await;
    let _ = send_obs_request(&mut ws_tx, "GetInputList", None).await;
    if !mic_source.trim().is_empty() {
        let _ = send_obs_request(
            &mut ws_tx,
            "GetInputMute",
            Some(json!({ "inputName": mic_source })),
        )
        .await;
    }

    let mut poll = tokio::time::interval(Duration::from_secs(1));
    let mut prev_bytes: Option<u64> = None;

    loop {
        tokio::select! {
            () = cancel.cancelled() => break,
            _ = poll.tick() => {
                if !mic_source.is_empty() {
                    let _ = send_obs_request(&mut ws_tx, "GetInputMute", Some(json!({"inputName": mic_source}))).await;
                }
                let _ = send_obs_request(&mut ws_tx, "GetStats", None).await;
                let _ = send_obs_request(&mut ws_tx, "GetStreamStatus", None).await;
                let _ = send_obs_request(&mut ws_tx, "GetRecordStatus", None).await;
            }
            Some(cmd) = req_rx.recv() => {
                match cmd {
                    ObsCommand::StartStream => {
                        let _ = send_obs_request(&mut ws_tx, "StartStream", None).await;
                    }
                    ObsCommand::StopStream => {
                        let _ = send_obs_request(&mut ws_tx, "StopStream", None).await;
                    }
                    ObsCommand::SetScene(name) => {
                        let _ = send_obs_request(
                            &mut ws_tx,
                            "SetCurrentProgramScene",
                            Some(json!({ "sceneName": name })),
                        )
                        .await;
                    }
                    ObsCommand::SetMicSource(name) => {
                        mic_source = name;
                        state.mic_known = false;
                        let _ = telemetry_tx.send_replace(state.clone());
                        if !mic_source.trim().is_empty() {
                            let _ = send_obs_request(
                                &mut ws_tx,
                                "GetInputMute",
                                Some(json!({ "inputName": mic_source })),
                            )
                            .await;
                        }
                    }
                    ObsCommand::ToggleMicMute(override_name) => {
                        let target = if !override_name.trim().is_empty() {
                            override_name
                        } else if !mic_source.trim().is_empty() {
                            mic_source.clone()
                        } else {
                            continue;
                        };
                        let _ = send_obs_request(
                            &mut ws_tx,
                            "ToggleInputMute",
                            Some(json!({ "inputName": target })),
                        )
                        .await;
                    }
                    ObsCommand::Connect(_) | ObsCommand::Disconnect => break,
                }
            }
            frame = ws_rx.next() => {
                let Some(Ok(msg)) = frame else { break };
                let WsMessage::Text(txt) = msg else { continue };
                let Ok(val) = serde_json::from_str::<Value>(&txt) else { continue };
                match val.get("op").and_then(Value::as_u64) {
                    Some(5) => {
                        let ev_type = val.pointer("/d/eventType").and_then(Value::as_str);
                        if ev_type == Some("CurrentProgramSceneChanged")
                            && let Some(scene) = val.pointer("/d/eventData/sceneName").and_then(Value::as_str)
                        {
                            state.current_scene = Some(scene.to_owned());
                            let _ = telemetry_tx.send_replace(state.clone());
                        } else if ev_type == Some("InputMuteStateChanged")
                            && let Some(name) = val.pointer("/d/eventData/inputName").and_then(Value::as_str)
                            && let Some(muted) = val.pointer("/d/eventData/inputMuted").and_then(Value::as_bool)
                            && !mic_source.is_empty() && name == mic_source
                        {
                            state.mic_known = true;
                            state.mic_muted = muted;
                            let _ = telemetry_tx.send_replace(state.clone());
                        }
                    }
                    Some(7) => {
                        let req_type = val.pointer("/d/requestType").and_then(Value::as_str).unwrap_or("");
                        let data = val.pointer("/d/responseData");
                        match req_type {
                            "GetStats" => {
                                if let Some(fps) = data.and_then(|d| d.get("activeFps")).and_then(Value::as_f64) {
                                    state.fps = fps;
                                }
                            }
                            "GetStreamStatus" => {
                                if let Some(d) = data {
                                    state.streaming = d.get("outputActive").and_then(Value::as_bool).unwrap_or(false);
                                    state.stream_timecode = d
                                        .get("outputTimecode")
                                        .and_then(Value::as_str)
                                        .unwrap_or("")
                                        .to_owned();
                                    let bytes = d.get("outputBytes").and_then(Value::as_u64).unwrap_or(0);
                                    if state.streaming {
                                        if let Some(prev) = prev_bytes {
                                            let delta = bytes.saturating_sub(prev);
                                            state.output_bitrate_kbps = (delta as f64 * 8.0) / 1000.0;
                                        }
                                        prev_bytes = Some(bytes);
                                    } else {
                                        prev_bytes = None;
                                        state.output_bitrate_kbps = 0.0;
                                    }
                                }
                                let _ = telemetry_tx.send_replace(state.clone());
                                let _ = event_tx.send(AppEvent::ObsStatus(Box::new(state.clone())));
                            }
                            "GetRecordStatus" => {
                                state.recording = data
                                    .and_then(|d| d.get("outputActive"))
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false);
                            }
                            "GetSceneList" => {
                                if let Some(d) = data {
                                    state.current_scene = d
                                        .get("currentProgramSceneName")
                                        .and_then(Value::as_str)
                                        .map(str::to_owned);
                                    if let Some(arr) = d.get("scenes").and_then(Value::as_array) {
                                        state.scenes = arr
                                            .iter()
                                            .filter_map(|s| s.get("sceneName").and_then(Value::as_str))
                                            .map(str::to_owned)
                                            .rev()
                                            .collect();
                                    }
                                    let _ = telemetry_tx.send_replace(state.clone());
                                }
                            }
                            "GetInputList" => {
                                if let Some(arr) = data.and_then(|d| d.get("inputs")).and_then(Value::as_array) {
                                    state.inputs = arr
                                        .iter()
                                        .filter_map(|i| i.get("inputName").and_then(Value::as_str))
                                        .map(str::to_owned)
                                        .collect();
                                    let _ = telemetry_tx.send_replace(state.clone());
                                }
                            }
                            "GetInputMute" | "ToggleInputMute" => {
                                if val.pointer("/d/requestId").and_then(Value::as_str) != Some(mic_source.as_str()) {
                                    continue;
                                }
                                let muted = data.and_then(|d| d.get("inputMuted")).and_then(Value::as_bool);
                                state.mic_known = muted.is_some();
                                state.mic_muted = muted.unwrap_or_default();
                                let _ = telemetry_tx.send_replace(state.clone());
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    let _ = telemetry_tx.send_replace(ObsTelemetry::default());
}

async fn send_obs_request<S>(
    ws_tx: &mut S,
    request_type: &str,
    request_data: Option<Value>,
) -> Result<(), ()>
where
    S: SinkExt<WsMessage> + Unpin,
{
    let request_id = match request_type {
        "GetInputMute" | "ToggleInputMute" => request_data.as_ref()
            .and_then(|v| v["inputName"].as_str()).unwrap_or_default().to_owned(),
        _ => Uuid::now_v7().to_string(),
    };
    let mut d = json!({
        "requestType": request_type,
        "requestId": request_id,
    });
    if let Some(data) = request_data {
        d["requestData"] = data;
    }
    let payload = json!({ "op": 6, "d": d });
    ws_tx
        .send(WsMessage::Text(payload.to_string().into()))
        .await
        .map_err(|_| ())
}

fn compute_auth(password: &str, salt: &str, challenge: &str) -> String {
    let mut h1 = Sha256::new();
    h1.update(password.as_bytes());
    h1.update(salt.as_bytes());
    let secret = B64.encode(h1.finalize());

    let mut h2 = Sha256::new();
    h2.update(secret.as_bytes());
    h2.update(challenge.as_bytes());
    B64.encode(h2.finalize())
}
