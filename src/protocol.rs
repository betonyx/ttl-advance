//! Core normalized events, commands, and status snapshots shared across
//! TTL ADVANCE modules and the local WebSocket Event Bus.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Default loopback port for the local Event Bus, Control API, and overlays.
pub const DEFAULT_EVENT_BUS_PORT: u16 = 17845;

/// Default loopback port for the Low-RAM Browser Bridge WebSocket server.
pub const DEFAULT_BROWSER_BRIDGE_PORT: u16 = 17846;

/// Default OBS WebSocket v5 port.
pub const DEFAULT_OBS_PORT: u16 = 4455;

/// Normalized chat message received from TikTok read-only ingest or simulator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub nickname: String,
    pub text: String,
    pub is_moderator: bool,
    pub timestamp: DateTime<Utc>,
    pub simulated: bool,
}

/// Normalized gift event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiftEvent {
    pub user_id: String,
    pub username: String,
    pub nickname: String,
    pub gift_name: String,
    pub coins: u64,
    pub repeat_count: u64,
    pub timestamp: DateTime<Utc>,
    pub simulated: bool,
}

/// Supported moderation actions on `www.tiktok.com/@<user>/live`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModActionKind {
    /// Silenciar - LIVE completo (single TikTok web mute duration).
    Mute,
    /// Bloquear (permanent block/ban).
    Ban,
}

impl ModActionKind {
    /// Human-readable lowercase verb for optional chat announcements.
    #[must_use]
    pub const fn past_tense(self) -> &'static str {
        match self {
            Self::Mute => "muted",
            Self::Ban => "banned",
        }
    }
}

/// Local audit record for every executed mute or ban (for manual undo visibility).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModRecord {
    pub id: String,
    pub action: ModActionKind,
    pub target_user_id: String,
    pub target_username: String,
    pub target_nickname: String,
    pub actor: String,
    pub reason: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub succeeded: bool,
    pub error: Option<String>,
}

/// Outbound write action dispatched exclusively via the Low-RAM Browser Bridge.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OutboundAction {
    SendChat {
        text: String,
    },
    Mod {
        kind: ModActionKind,
        target_username: String,
        target_nickname: Option<String>,
        actor: String,
        reason: Option<String>,
        announce_in_chat: bool,
    },
}

impl OutboundAction {
    /// Returns `true` for high-priority moderation actions that jump ahead of chat posts.
    #[must_use]
    pub const fn is_high_priority(&self) -> bool {
        matches!(self, Self::Mod { .. })
    }
}

/// Circuit breaker state protecting the main TikTok account from outbound spam/captchas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum CircuitBreakerState {
    #[default]
    Closed,
    Open {
        reason: String,
    },
}

/// Live status of the read-only TikTok ingest plane (Option A).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum IngestStatus {
    #[default]
    Disconnected,
    Connecting { handle: String },
    Connected { handle: String, room_id: String },
    Error { message: String },
}

/// Live status of the write-only Low-RAM Browser Bridge (Option B).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BridgeStatus {
    pub connected: bool,
    pub ready: bool,
    pub port: u16,
    pub page_url: Option<String>,
}

/// Live OBS WebSocket v5 telemetry snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ObsTelemetry {
    pub connected: bool,
    pub streaming: bool,
    pub recording: bool,
    pub current_scene: Option<String>,
    pub scenes: Vec<String>,
    pub inputs: Vec<String>,
    #[serde(default)]
    pub mic_known: bool,
    pub mic_muted: bool,
    pub fps: f64,
    pub output_bitrate_kbps: f64,
    pub stream_timecode: String,
    pub last_error: Option<String>,
}

/// Declarative addon manifest discovered in `./addons/<name>/manifest.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddonManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub entry: Option<String>,
}

/// Single entry in the Top 3 leaderboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopEntry {
    pub username: String,
    pub nickname: String,
    pub score: u64,
    pub coins: u64,
    pub active_minutes: u64,
    pub messages: u64,
}

/// Live progress update for the active stream goal overlay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalSnapshot {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub style: String,
    pub current: u64,
    pub target: u64,
    pub recent_contributor: Option<String>,
}

/// Single queued song request for Spotify / Music Queue overlay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedSong {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub uri: String,
    pub requester: String,
    pub requester_id: String,
}

/// Live snapshot of the Music Queue & Now Playing state (for OBS overlay & VR HUD).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicSnapshot {
    pub connected: bool,
    pub playing: bool,
    pub now_playing: Option<QueuedSong>,
    #[serde(default)]
    pub volume_percent: Option<u8>,
    pub queue: Vec<QueuedSong>,
}

/// Unified event envelope broadcast to the UI and all connected addons/overlays.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", content = "data", rename_all = "snake_case")]
pub enum AppEvent {
    Chat(Box<ChatMessage>),
    Gift(Box<GiftEvent>),
    Follow {
        user_id: String,
        username: String,
        nickname: String,
        simulated: bool,
    },
    Subscribe {
        user_id: String,
        username: String,
        nickname: String,
        simulated: bool,
    },
    Like {
        user_id: String,
        username: String,
        count: u64,
        total: u64,
        simulated: bool,
    },
    Join {
        user_id: String,
        username: String,
        nickname: String,
    },
    ViewerCount {
        count: u64,
    },
    GoalUpdate(Box<GoalSnapshot>),
    GoalReached {
        goal_id: String,
        label: String,
        target: u64,
        simulated: bool,
    },
    LeaderboardUpdate {
        mode: String,
        entries: Vec<TopEntry>,
    },
    MusicUpdate(Box<MusicSnapshot>),
    SongRequestsStatus {
        open: bool,
    },
    BuddyAction {
        username: String,
        action: String,
    },
    TtsSpeak {
        text: String,
        voice: String,
        rate: f32,
        volume: u8,
        audio_url: Option<String>,
    },
    ModAction(Box<ModRecord>),
    ObsStatus(Box<ObsTelemetry>),
    OverlayPresetsUpdated,
    OverlayVolume {
        volume: u8,
    },
    TtsAbort,
    SystemNotice {
        level: String,
        message: String,
    },
}
