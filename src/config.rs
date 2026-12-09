//! Application configuration persisted to `ttl_advance.toml`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::protocol::{
    DEFAULT_BROWSER_BRIDGE_PORT, DEFAULT_EVENT_BUS_PORT, DEFAULT_OBS_PORT,
};

/// Minimum allowed outbound write cooldown in milliseconds (main-account safety floor).
pub const MIN_WRITE_COOLDOWN_MS: u64 = 2000;
/// Default outbound write cooldown in milliseconds.
pub const DEFAULT_WRITE_COOLDOWN_MS: u64 = 3500;

/// Configuration load/save errors.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read config file: {0}")]
    Read(#[from] std::io::Error),
    #[error("failed to parse config TOML: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("failed to serialize config TOML: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// OBS WebSocket v5 connection settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ObsConfig {
    pub host: String,
    pub port: u16,
    pub password: String,
    pub auto_connect: bool,
    /// OBS audio input name to toggle from the VR HUD (e.g. `"Mic/Aux"`, `"K3"`, `"Virtual Desktop"`).
    pub mic_source: String,
}

impl Default for ObsConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: DEFAULT_OBS_PORT,
            password: String::new(),
            auto_connect: false,
            mic_source: "Mic/Aux".to_owned(),
        }
    }
}

/// Standalone SteamVR HUD settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VrHudConfig {
    /// HUD body font size in texture pixels.
    pub text_size: u8,
    /// Visible height in messages / songs (default 5).
    pub rows: usize,
    /// Default attachment used when launching the HUD.
    pub attach: String,
    /// Default panel opacity in percent.
    pub opacity: u8,
    /// Physical width as a percentage of the selected attachment's default.
    pub scale: u8,
}

impl Default for VrHudConfig {
    fn default() -> Self {
        Self {
            text_size: 22,
            rows: 5,
            attach: "left_hand".to_owned(),
            opacity: 96,
            scale: 100,
        }
    }
}

/// Moderation and safety settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ModerationConfig {
    /// Trusted moderator handles or numeric TikTok user IDs (lowercase, without `@`).
    pub trusted_mods: Vec<String>,
    /// Option B: allow trusted moderators to trigger `@user !ban [reason]` (OFF by default).
    pub allow_mod_ban: bool,
    /// Optional chat announcement when the streamer clicks Mute/Ban (`user __ muted/banned`).
    pub announce_streamer_actions: bool,
    /// Optional chat announcement when a moderator runs `!mute`/`!ban`.
    pub announce_mod_actions: bool,
    /// Hard minimum cooldown between any two outbound TikTok writes (clamped `>= 2000 ms`).
    pub write_cooldown_ms: u64,
}

impl Default for ModerationConfig {
    fn default() -> Self {
        Self {
            trusted_mods: Vec::new(),
            allow_mod_ban: false,
            announce_streamer_actions: false,
            announce_mod_actions: false,
            write_cooldown_ms: DEFAULT_WRITE_COOLDOWN_MS,
        }
    }
}

impl ModerationConfig {
    /// Returns the effective write cooldown clamped to the safety floor.
    #[must_use]
    pub fn clamped_cooldown_ms(&self) -> u64 {
        self.write_cooldown_ms.max(MIN_WRITE_COOLDOWN_MS)
    }

    /// Checks whether a chat sender is authorized to run moderator commands.
    #[must_use]
    pub fn is_trusted_mod(&self, user_id: &str, username: &str, platform_is_mod: bool) -> bool {
        if platform_is_mod {
            return true;
        }
        let norm_id = user_id.trim().to_ascii_lowercase();
        let norm_user = username.trim().trim_start_matches('@').to_ascii_lowercase();
        self.trusted_mods.iter().any(|entry| {
            let e = entry.trim().trim_start_matches('@').to_ascii_lowercase();
            !e.is_empty() && (e == norm_id || e == norm_user)
        })
    }
}

/// Universal OSC trigger kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OscTrigger {
    Gift { min_coins: u64 },
    Follow,
    ChatCommand { command: String },
    GoalReached,
}

/// Universal OSC argument value type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum OscValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    /// Supports `{user}`, `{gift}`, `{coins}` placeholders; for VRChat `/chatbox/input`,
    /// automatically appends `true` (send immediately) + `false` (no SFX).
    String(String),
}

/// One mapping rule from a TikTok event to a UDP OSC packet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OscRule {
    pub name: String,
    pub enabled: bool,
    pub trigger: OscTrigger,
    pub address: String,
    pub value: OscValue,
    /// Optional auto-revert pulse delay in ms (for Bool/Int/Float parameters).
    pub revert_after_ms: Option<u64>,
}

/// Universal OSC router configuration (works with VRChat, Resonite, Unity/Godot, DAWs, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OscConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub min_interval_ms: u64,
    pub rules: Vec<OscRule>,
}

impl Default for OscConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            host: "127.0.0.1".to_owned(),
            port: 9000,
            min_interval_ms: 250,
            rules: Self::vrchat_preset_rules(),
        }
    }
}

impl OscConfig {
    /// Ready-to-use VRChat OSC preset rules.
    #[must_use]
    pub fn vrchat_preset_rules() -> Vec<OscRule> {
        vec![
            OscRule {
                name: "VRC Gift Pulse".to_owned(),
                enabled: true,
                trigger: OscTrigger::Gift { min_coins: 1 },
                address: "/avatar/parameters/GiftPulse".to_owned(),
                value: OscValue::Bool(true),
                revert_after_ms: Some(3000),
            },
            OscRule {
                name: "VRC Gift Chatbox".to_owned(),
                enabled: true,
                trigger: OscTrigger::Gift { min_coins: 10 },
                address: "/chatbox/input".to_owned(),
                value: OscValue::String("Thanks @{user} for {gift} ({coins} coins)!".to_owned()),
                revert_after_ms: None,
            },
            OscRule {
                name: "VRC Goal Celebration".to_owned(),
                enabled: true,
                trigger: OscTrigger::GoalReached,
                address: "/avatar/parameters/GoalReached".to_owned(),
                value: OscValue::Bool(true),
                revert_after_ms: Some(5000),
            },
        ]
    }
}

/// Stream goal configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GoalConfig {
    pub label: String,
    /// `"coins"`, `"likes"`, or `"followers"`.
    pub kind: String,
    /// `"bar"`, `"circle"`, or `"jar"`.
    pub style: String,
    pub target: u64,
    pub auto_level_up: bool,
    pub level_up_step: u64,
}

impl Default for GoalConfig {
    fn default() -> Self {
        Self {
            label: "Stream Goal".to_owned(),
            kind: "coins".to_owned(),
            style: "jar".to_owned(),
            target: 500,
            auto_level_up: false,
            level_up_step: 500,
        }
    }
}

/// Top 3 leaderboard weighting configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LeaderboardConfig {
    /// `"combined"`, `"gifts"`, or `"watch_time"`.
    pub mode: String,
    pub w_coins: u64,
    pub w_minutes: u64,
    pub w_likes: u64,
    pub w_messages: u64,
}

impl Default for LeaderboardConfig {
    fn default() -> Self {
        Self {
            mode: "combined".to_owned(),
            w_coins: 10,
            w_minutes: 5,
            w_likes: 1,
            w_messages: 2,
        }
    }
}

/// OBS-Audio Text-to-Speech configuration (zero virtual audio devices).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TtsConfig {
    pub enabled: bool,
    /// `"browser"` (OBS Web Speech), `"edge_tts"` (Cloud Neural), `"piper_onnx"` (Local Neural), or `"custom_addon"`.
    pub engine: String,
    /// Optional local model path (`.onnx` / custom addon voice pack).
    pub model_path: String,
    pub require_command: bool,
    pub command: String,
    pub read_username: bool,
    pub read_gifts: bool,
    pub min_gift_coins: u64,
    pub voice: String,
    pub rate: f32,
    pub volume: u8,
    pub max_chars: usize,
    pub cooldown_secs: u64,
}

impl Default for TtsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            engine: "browser".to_owned(),
            model_path: String::new(),
            require_command: true,
            command: "!tts".to_owned(),
            read_username: true,
            read_gifts: false,
            min_gift_coins: 1,
            voice: String::new(),
            rate: 1.05,
            volume: 85,
            max_chars: 140,
            cooldown_secs: 6,
        }
    }
}

/// Spotify Premium Song Requests configuration (with Active Viewer / Still Watching + V1 Rules).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SpotifyConfig {
    pub enabled: bool,
    pub client_id: String,
    pub client_secret: String,
    /// OAuth Redirect URI registered in the Spotify Developer Dashboard.
    pub redirect_uri: String,
    /// Comma-separated chat commands (e.g. `"!sr, !rola"`).
    pub command: String,
    /// Viewer queue limit per user (streamer requests are always unlimited).
    pub max_songs_per_user: usize,
    /// Maximum track duration in seconds for viewer requests (`0` = unlimited).
    pub max_duration_secs: u64,
    /// Only allow viewers who have sent a gift this session.
    pub gifts_only: bool,
    /// Reject tracks flagged as explicit by Spotify.
    pub block_explicit: bool,
    /// Prevent duplicate tracks currently in the queue.
    pub no_duplicates: bool,
    /// Prevent repeating tracks already played during this stream.
    pub no_stream_repeats: bool,
    /// Minimum session interactions (likes/chats/gifts) required before requesting.
    pub min_participation_score: u64,
    /// Auto-skip queued songs if requester hasn't interacted within this many minutes.
    pub still_watching_minutes: u64,
    /// Banned song titles or Spotify URIs (case-insensitive match).
    pub banned_songs: Vec<String>,
}

impl Default for SpotifyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            client_id: String::new(),
            client_secret: String::new(),
            redirect_uri: format!("http://127.0.0.1:{DEFAULT_EVENT_BUS_PORT}/api/spotify/callback"),
            command: "!sr".to_owned(),
            max_songs_per_user: 2,
            max_duration_secs: 360,
            gifts_only: false,
            block_explicit: false,
            no_duplicates: true,
            no_stream_repeats: true,
            min_participation_score: 1,
            still_watching_minutes: 10,
            banned_songs: Vec::new(),
        }
    }
}

/// Customizable side-stripe colors for the Chat feed (accent bar only, never text).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatColorsConfig {
    pub non_follower: String,
    pub follower: String,
    pub moderator: String,
    pub streamer: String,
    pub fanclub: String,
    pub gift: String,
    pub follow: String,
}

impl Default for ChatColorsConfig {
    fn default() -> Self {
        Self {
            non_follower: "#ef4444".to_owned(),
            follower: "#38bdf8".to_owned(),
            moderator: "#a855f7".to_owned(),
            streamer: "#0ea5e9".to_owned(),
            fanclub: "#f97316".to_owned(),
            gift: "#facc15".to_owned(),
            follow: "#22c55e".to_owned(),
        }
    }
}

/// Root persisted application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub active_profile: String,
    pub theme: String,
    pub language: String,
    pub show_status_bar: bool,
    pub master_overlay_volume: u8,
    pub tiktok_handle: String,
    pub event_bus_port: u16,
    pub browser_bridge_port: u16,
    pub obs: ObsConfig,
    pub moderation: ModerationConfig,
    pub osc: OscConfig,
    pub goal: GoalConfig,
    pub leaderboard: LeaderboardConfig,
    pub tts: TtsConfig,
    pub spotify: SpotifyConfig,
    pub chat_colors: ChatColorsConfig,
    pub vr_hud: VrHudConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_profile: "Default".to_owned(),
            theme: "onyx".to_owned(),
            language: "en-US".to_owned(),
            show_status_bar: true,
            master_overlay_volume: 100,
            tiktok_handle: String::new(),
            event_bus_port: DEFAULT_EVENT_BUS_PORT,
            browser_bridge_port: DEFAULT_BROWSER_BRIDGE_PORT,
            obs: ObsConfig::default(),
            moderation: ModerationConfig::default(),
            osc: OscConfig::default(),
            goal: GoalConfig::default(),
            leaderboard: LeaderboardConfig::default(),
            tts: TtsConfig::default(),
            spotify: SpotifyConfig::default(),
            chat_colors: ChatColorsConfig::default(),
            vr_hud: VrHudConfig::default(),
        }
    }
}

impl AppConfig {
    /// Default config file path next to the current working directory.
    #[must_use]
    pub fn default_path() -> PathBuf {
        PathBuf::from("ttl_advance.toml")
    }

    /// Directory storing named user configuration profiles (`./profiles/<name>.toml`).
    #[must_use]
    pub fn profiles_dir() -> PathBuf {
        PathBuf::from("profiles")
    }

    /// Lists saved named profile stems in `./profiles/`.
    #[must_use]
    pub fn list_profiles() -> Vec<String> {
        let mut names = vec!["Default".to_owned()];
        if let Ok(entries) = std::fs::read_dir(Self::profiles_dir()) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("toml")
                    && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                    && stem != "Default"
                {
                    names.push(stem.to_owned());
                }
            }
        }
        names.sort();
        names.dedup();
        names
    }

    /// Saves a named profile into `./profiles/<name>.toml`.
    pub fn save_profile(&mut self, name: &str) -> Result<(), ConfigError> {
        let clean = sanitize_profile_name(name);
        let dir = Self::profiles_dir();
        std::fs::create_dir_all(&dir)?;
        self.active_profile = clean.clone();
        self.save(&dir.join(format!("{clean}.toml")))?;
        self.save(&Self::default_path())
    }

    /// Loads a named profile from `./profiles/<name>.toml`.
    pub fn load_profile(name: &str) -> Result<Self, ConfigError> {
        let clean = sanitize_profile_name(name);
        let path = Self::profiles_dir().join(format!("{clean}.toml"));
        let mut cfg = Self::load_or_default(&path)?;
        cfg.active_profile = clean;
        Ok(cfg)
    }

    /// Renames a saved profile cleanly.
    pub fn rename_profile(&mut self, old_name: &str, new_name: &str) -> Result<(), ConfigError> {
        let old_clean = sanitize_profile_name(old_name);
        let new_clean = sanitize_profile_name(new_name);
        let dir = Self::profiles_dir();
        let old_path = dir.join(format!("{old_clean}.toml"));
        let new_path = dir.join(format!("{new_clean}.toml"));
        if old_path.exists() && old_path != new_path {
            std::fs::rename(old_path, new_path)?;
        }
        self.save_profile(&new_clean)
    }

    /// Loads config from disk or returns defaults if the file does not exist yet.
    pub fn load_or_default(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        let mut cfg: Self = toml::from_str(&raw)?;
        cfg.moderation.write_cooldown_ms = cfg.moderation.clamped_cooldown_ms();
        Ok(cfg)
    }

    /// Saves config atomically to disk (write `.tmp` then rename).
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        let serialized = toml::to_string_pretty(self)?;
        atomic_write(path, serialized.as_bytes())?;
        Ok(())
    }
}

/// Atomically writes bytes to `path` by writing a sibling `.tmp` file then renaming it.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp_path = PathBuf::from(tmp);
    std::fs::write(&tmp_path, bytes)?;
    std::fs::rename(&tmp_path, path)
}

fn sanitize_profile_name(raw: &str) -> String {
    let s: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' '))
        .collect();
    let t = s.trim();
    if t.is_empty() {
        "Default".to_owned()
    } else {
        t.to_owned()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn older_vr_settings_keep_the_anchor_and_get_default_opacity() -> anyhow::Result<()> {
        let config: super::VrHudConfig = toml::from_str("rows = 8\nattach = \"right\"\nmode = \"ovr_toolkit\"")?;
        assert_eq!(config.rows, 8);
        assert_eq!(config.attach, "right");
        assert_eq!(config.opacity, super::VrHudConfig::default().opacity);
        assert_eq!(config.scale, super::VrHudConfig::default().scale);
        Ok(())
    }

    use super::*;

    #[test]
    fn trusted_mod_matches_id_or_handle_case_insensitively() {
        let cfg = ModerationConfig {
            trusted_mods: vec!["@AliceMod".to_owned(), "998877".to_owned()],
            ..ModerationConfig::default()
        };
        assert!(cfg.is_trusted_mod("1", "alicemod", false));
        assert!(cfg.is_trusted_mod("998877", "random", false));
        assert!(cfg.is_trusted_mod("2", "stranger", true));
        assert!(!cfg.is_trusted_mod("2", "stranger", false));
    }
}
