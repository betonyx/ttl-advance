//! Loopback-only (`127.0.0.1`) Local Event Bus, Control API (VR-ready),
//! and Addon Manifest discovery server.

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::sync::{Arc, RwLock};

use axum::body::Bytes;
use axum::extract::Path as AxumPath;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::Request;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use tracing::info;

use crate::browser_bridge::BrowserBridgeHandle;
use crate::config::{ChatColorsConfig, VrHudConfig};
use crate::moderation::ModerationHandle;
use crate::obs::ObsHandle;
use crate::overlay_presets::{PresetStore, scan_overlay_assets};
use crate::protocol::{AddonManifest, AppEvent, GiftEvent};
use crate::spotify::{PlaybackAction, SpotifyHandle};
use crate::tiktok_ingest::IngestHandle;
use crate::tracker::TrackerHandle;
use crate::tts::TtsHandle;

/// Live UI-editable preferences shared with overlays and the SteamVR HUD.
#[derive(Debug, Clone)]
pub struct SharedUiPrefs {
    pub theme: Option<crate::theme::DesignPack>,
    pub language: String,
    pub chat_colors: ChatColorsConfig,
    pub vr_hud: VrHudConfig,
    pub tiktok_handle: String,
}

#[derive(Clone)]
struct BusState {
    event_tx: broadcast::Sender<AppEvent>,
    ingest: IngestHandle,
    bridge: BrowserBridgeHandle,
    obs: ObsHandle,
    moderation: ModerationHandle,
    tracker: TrackerHandle,
    presets: PresetStore,
    spotify: SpotifyHandle,
    tts: TtsHandle,
    ui_prefs: Arc<RwLock<SharedUiPrefs>>,
    port: u16,
    overlay_ack: Arc<RwLock<Option<(String, String)>>>,
}

/// Service handles mounted into the loopback Event Bus & Overlay server.
pub struct EventBusServices {
    pub event_tx: broadcast::Sender<AppEvent>,
    pub ingest: IngestHandle,
    pub bridge: BrowserBridgeHandle,
    pub obs: ObsHandle,
    pub moderation: ModerationHandle,
    pub tracker: TrackerHandle,
    pub presets: PresetStore,
    pub spotify: SpotifyHandle,
    pub tts: TtsHandle,
    pub ui_prefs: Arc<RwLock<SharedUiPrefs>>,
}

/// Starts the loopback-only Event Bus, Control API, and Overlay host on `127.0.0.1:<port>`.
pub async fn start_event_bus(
    port: u16,
    services: EventBusServices,
    cancel: CancellationToken,
) -> Result<u16, std::io::Error> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let listener = TcpListener::bind(addr).await?;
    let actual_port = listener.local_addr()?.port();

    let state = BusState {
        overlay_ack: Arc::new(RwLock::new(None)),
        event_tx: services.event_tx,
        ingest: services.ingest,
        bridge: services.bridge,
        obs: services.obs,
        moderation: services.moderation,
        tracker: services.tracker,
        presets: services.presets,
        spotify: services.spotify,
        tts: services.tts,
        ui_prefs: services.ui_prefs,
        port: actual_port,
    };

    let app = Router::new()
        .route("/ws/events", get(ws_events_handler))
        .route("/editor", get(serve_editor_page))
        .route("/overlay", get(serve_scene_page))
        .route("/api/status", get(api_status))
        .route("/api/state", get(api_overlay_state))
        .route("/api/overlay-applied", get(applied_overlay).post(acknowledge_overlay))
        .route("/api/presets", get(api_get_presets).post(api_save_presets))
        .route("/api/assets", get(api_list_assets))
        .route(
            "/api/assets/upload",
            post(api_upload_asset).layer(DefaultBodyLimit::max(15 * 1024 * 1024)),
        )
        .route("/api/addons", get(api_addons))
        .route("/api/simulate/{kind}", post(api_simulate))
        .route("/api/spotify/callback", get(api_spotify_callback))
        .route("/api/music/state", get(api_music_state))
        .route("/api/music/next", post(api_music_next))
        .route("/api/music/play-pause", post(api_music_toggle))
        .route("/api/music/volume", post(api_music_volume))
        .route("/api/control/stop-stream", post(api_stop_stream))
        .route("/api/control/obs-mic-mute", post(api_obs_mic_mute))
        .route("/api/control/tts-abort", post(api_tts_abort))
        .route("/api/control/tts-speak", post(api_tts_speak))
        .route("/overlays/{file}", get(serve_overlay_file))
        .route("/assets/{file}", get(serve_asset_file))
        .layer(middleware::from_fn(reject_foreign_origin))
        .with_state(state);

    tokio::spawn(async move {
        info!(port = actual_port, "Local Event Bus & Control API listening on 127.0.0.1");
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                cancel.cancelled().await;
            })
            .await;
    });

    Ok(actual_port)
}

async fn reject_foreign_origin(req: Request, next: Next) -> Response {
    if req.method() == Method::POST
        && let Some(origin) = req.headers().get(header::ORIGIN).and_then(|v| v.to_str().ok())
    {
        let allowed = reqwest::Url::parse(origin).is_ok_and(|url| {
            url.scheme() == "http" && matches!(url.host_str(), Some("127.0.0.1" | "localhost"))
        });
        if !allowed {
            return StatusCode::FORBIDDEN.into_response();
        }
    }
    next.run(req).await
}

async fn ws_events_handler(ws: WebSocketUpgrade, State(state): State<BusState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws_client(socket, state.event_tx.subscribe()))
}

async fn handle_ws_client(mut socket: WebSocket, mut rx: broadcast::Receiver<AppEvent>) {
    loop {
        tokio::select! {
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Ping(payload))) => {
                    if socket.send(Message::Pong(payload)).await.is_err() {
                        break;
                    }
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                _ => {}
            },
            event = rx.recv() => {
                let event = match event {
                    Ok(event) => event,
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                };
                let Ok(text) = serde_json::to_string(&event) else { continue };
                if socket.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        }
    }
}

async fn api_status(State(state): State<BusState>) -> Json<Value> {
    Json(json!({
        "utc_now": Utc::now(),
        "ingest": state.ingest.status(),
        "bridge": state.bridge.status(),
        "obs": state.obs.telemetry(),
        "circuit_breaker": state.moderation.breaker_state(),
    }))
}

async fn api_addons() -> Json<Vec<AddonManifest>> {
    Json(discover_addons(Path::new("addons")))
}

async fn api_stop_stream(State(state): State<BusState>) -> Json<Value> {
    state.obs.stop_stream();
    Json(json!({ "ok": true }))
}

async fn api_obs_mic_mute(State(state): State<BusState>) -> Json<Value> {
    let obs = state.obs.telemetry();
    if !obs.connected || !obs.mic_known {
        return Json(json!({"ok": false, "error": "Microphone unavailable"}));
    }
    state.obs.toggle_mic_mute(String::new());
    Json(json!({ "ok": true }))
}

async fn api_tts_abort(State(state): State<BusState>) -> Json<Value> {
    state.tts.panic_abort();
    Json(json!({ "ok": true }))
}

#[derive(serde::Deserialize)]
struct TtsSpeakReq {
    text: String,
    audio_url: Option<String>,
}

async fn api_tts_speak(
    State(state): State<BusState>,
    Json(req): Json<TtsSpeakReq>,
) -> Json<Value> {
    let accepted = state.tts.speak_now(req.text, req.audio_url);
    Json(json!({ "ok": accepted }))
}

#[derive(serde::Deserialize)]
struct SpotifyCallbackQuery {
    code: Option<String>,
}

async fn api_spotify_callback(
    Query(q): Query<SpotifyCallbackQuery>,
    State(state): State<BusState>,
) -> impl IntoResponse {
    if let Some(code) = q.code {
        let mut redirect = state.spotify.redirect_uri();
        if redirect.trim().is_empty() {
            redirect = format!("http://127.0.0.1:{}/api/spotify/callback", state.port);
        }
        state.spotify.exchange_code(code, redirect);
        (
            StatusCode::OK,
            "Spotify connected! You can close this tab and return to TTL ADVANCE.",
        )
    } else {
        (StatusCode::BAD_REQUEST, "Missing Spotify authorization code.")
    }
}

async fn api_music_state(State(state): State<BusState>) -> Json<Value> {
    Json(json!(state.spotify.snapshot()))
}

async fn api_music_next(State(state): State<BusState>) -> Json<Value> {
    playback_result(&state.spotify, PlaybackAction::Next).await
}

async fn api_music_toggle(State(state): State<BusState>) -> Json<Value> {
    playback_result(&state.spotify, PlaybackAction::Toggle).await
}

#[derive(serde::Deserialize)]
struct VolumeStep {
    step: i8,
}

async fn api_music_volume(
    State(state): State<BusState>,
    Json(change): Json<VolumeStep>,
) -> Json<Value> {
    if !matches!(change.step, -5 | 5) {
        return Json(json!({"ok": false, "error": "Volume step must be -5 or 5"}));
    }
    playback_result(&state.spotify, PlaybackAction::AdjustVolume(change.step)).await
}

async fn playback_result(spotify: &SpotifyHandle, action: PlaybackAction) -> Json<Value> {
    match spotify.control_playback(action).await {
        Ok(()) => Json(json!({"ok": true})),
        Err(error) => Json(json!({"ok": false, "error": error})),
    }
}

async fn api_overlay_state(State(state): State<BusState>) -> Json<Value> {
    let goal = state.tracker.goal_snapshot();
    let (lb_mode, top10) = state.tracker.top3_snapshot();
    let labels = state.tracker.labels_snapshot();
    let stats = state.tracker.stats_snapshot();
    let music = state.spotify.snapshot();
    let prefs = state.ui_prefs.read().ok().map(|g| g.clone());
    Json(json!({
        "goal": goal,
        "leaderboard": { "mode": lb_mode, "entries": top10 },
        "labels": labels,
        "stats": stats,
        "music": music,
        "roles": prefs.as_ref().and_then(|p| p.theme.as_ref()).map(crate::theme::DesignPack::status_colors),
        "theme": prefs.as_ref().and_then(|p| p.theme.as_ref()),
        "language": prefs.as_ref().map(|p| &p.language),
        "vr_hud": prefs.as_ref().map(|p| &p.vr_hud),
        "chat_colors": prefs.as_ref().map(|p| &p.chat_colors),
        "tiktok_handle": prefs.as_ref().map(|p| p.tiktok_handle.as_str()).unwrap_or(""),
    }))
}

async fn applied_overlay(State(state): State<BusState>) -> Json<Value> {
    let ack = state.overlay_ack.read().ok().and_then(|guard| guard.clone());
    Json(ack.map_or(Value::Null, |(revision, name)| json!({"revision": revision, "name": name})))
}

#[derive(serde::Deserialize)]
struct OverlayReceipt {
    revision: String,
    name: String,
}

async fn acknowledge_overlay(State(state): State<BusState>, Json(receipt): Json<OverlayReceipt>) -> StatusCode {
    let doc = state.presets.get_all();
    if doc["revision"].as_str() != Some(receipt.revision.as_str())
        || doc["active_preset"].as_str() != Some(receipt.name.as_str())
    {
        return StatusCode::CONFLICT;
    }
    if let Ok(mut ack) = state.overlay_ack.write() {
        *ack = Some((receipt.revision, receipt.name));
    }
    StatusCode::NO_CONTENT
}

async fn api_get_presets(State(state): State<BusState>) -> Json<Value> {
    Json(state.presets.get_all())
}

async fn api_save_presets(
    State(state): State<BusState>,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    match state.presets.replace_all(payload) {
        Ok(()) => {
            let _ = state.event_tx.send(AppEvent::OverlayPresetsUpdated);
            (StatusCode::OK, Json(json!({ "ok": true })))
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": err.to_string() })),
        ),
    }
}

async fn api_list_assets() -> Json<Value> {
    Json(json!(scan_overlay_assets(Path::new("overlay_assets"))))
}

#[derive(serde::Deserialize)]
struct UploadQuery {
    name: String,
}

async fn api_upload_asset(Query(q): Query<UploadQuery>, body: Bytes) -> impl IntoResponse {
    let raw_name = q.name.trim();
    let safe_name: String = raw_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' '))
        .collect();
    let safe_name = safe_name.trim().to_owned();
    if safe_name.is_empty() || safe_name.contains("..") {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "invalid filename" })),
        );
    }
    let ext = Path::new(&safe_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let allowed = matches!(
        ext.as_str(),
        "gif" | "png" | "jpg" | "jpeg" | "webp" | "svg" | "mp3" | "wav" | "ogg" | "m4a"
    );
    if !allowed {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": "unsupported file type" })),
        );
    }
    if let Err(err) = tokio::fs::create_dir_all("overlay_assets").await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": err.to_string() })),
        );
    }
    let dest = Path::new("overlay_assets").join(&safe_name);
    match tokio::fs::write(&dest, &body).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "ok": true, "filename": safe_name })),
        ),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "ok": false, "error": err.to_string() })),
        ),
    }
}

async fn api_simulate(
    AxumPath(kind): AxumPath<String>,
    State(state): State<BusState>,
) -> Json<Value> {
    match kind.as_str() {
        "follow" => {
            let _ = state.event_tx.send(AppEvent::Follow {
                user_id: "sim_1".to_owned(),
                username: "test_follower".to_owned(),
                nickname: "Test Follower".to_owned(),
                simulated: true,
            });
        }
        "sub" => {
            let _ = state.event_tx.send(AppEvent::Subscribe {
                user_id: "sim_2".to_owned(),
                username: "test_sub".to_owned(),
                nickname: "Test Sub".to_owned(),
                simulated: true,
            });
        }
        "gift" => {
            let _ = state.event_tx.send(AppEvent::Gift(Box::new(GiftEvent {
                user_id: "sim_3".to_owned(),
                username: "test_gifter".to_owned(),
                nickname: "Test Gifter".to_owned(),
                gift_name: "Galaxy".to_owned(),
                coins: 100,
                repeat_count: 1,
                timestamp: Utc::now(),
                simulated: true,
            })));
        }
        "goal" => {
            let snap = state.tracker.goal_snapshot();
            let _ = state.event_tx.send(AppEvent::GoalReached {
                goal_id: snap.id,
                label: snap.label,
                target: snap.target,
                simulated: true,
            });
        }
        _ => return Json(json!({ "ok": false, "error": "unknown simulate kind" })),
    }
    Json(json!({ "ok": true }))
}

async fn serve_editor_page() -> Response {
    serve_safe_file(Path::new("overlays"), "editor.html").await
}

async fn serve_scene_page() -> Response {
    serve_safe_file(Path::new("overlays"), "scene.html").await
}

async fn serve_overlay_file(AxumPath(file): AxumPath<String>) -> Response {
    serve_safe_file(Path::new("overlays"), &file).await
}

async fn serve_asset_file(AxumPath(file): AxumPath<String>) -> Response {
    serve_safe_file(Path::new("overlay_assets"), &file).await
}

async fn serve_safe_file(root: &Path, file: &str) -> Response {
    if file.is_empty()
        || file.contains("..")
        || file.contains('/')
        || file.contains('\\')
    {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let path = root.join(file);
    let Ok(bytes) = tokio::fs::read(&path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mime = match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "application/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        _ => "application/octet-stream",
    };
    let mut resp = bytes.into_response();
    if let Ok(val) = HeaderValue::from_str(mime) {
        resp.headers_mut().insert(header::CONTENT_TYPE, val);
    }
    resp
}

/// Scans `./addons/*/manifest.json` for installed static or process addons.
#[must_use]
pub fn discover_addons(dir: &Path) -> Vec<AddonManifest> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut manifests = Vec::new();
    for entry in entries.flatten() {
        let manifest_path = entry.path().join("manifest.json");
        if let Ok(raw) = std::fs::read_to_string(&manifest_path)
            && let Ok(manifest) = serde_json::from_str::<AddonManifest>(&raw)
        {
            manifests.push(manifest);
        }
    }
    manifests
}
