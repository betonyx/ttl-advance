//! Native dockable `egui` + `egui_dock` UI matching OBS Studio & V1 ergonomics:
//! - Top menu bar: File (Preferences, Overlay Studio, Profiles Save/Load/Save As), View, Panels, Help
//! - Dockable panels: Chat (full-width color-striped cards + inline Mute/Ban + sticky input),
//!   Song Request (full-width selectable cards + bottom sticky Play/Next/Skip/Ban/Clear),
//!   Start Live (OBS-style control dock with side-by-side Overlay & TTS volume),
//!   OSC & VR, Moderation, Logs
//! - Real separate OS windows (via `show_viewport_immediate`, resizable, Esc-to-close) for Preferences & About
//! - Toggleable bottom OBS Status Bar (OBS + Bitrate + FPS + Spotify Status + Live Status).

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use chrono::{DateTime, Utc};
use egui::{Color32, RichText, Ui};
use egui_dock::{DockArea, DockState, NodeIndex, Style, TabViewer};
use tokio::sync::broadcast;

use crate::browser_bridge::BrowserBridgeHandle;
use crate::config::{AppConfig, OscConfig, OscRule, OscTrigger, OscValue};
use crate::event_bus::{SharedUiPrefs, discover_addons};
use crate::i18n::{LANGUAGES, tr};
use crate::moderation::{ModerationHandle, parse_mod_command};
use crate::obs::ObsHandle;
use crate::osc::OscHandle;
use crate::protocol::{
    AddonManifest, AppEvent, ChatMessage, CircuitBreakerState, IngestStatus, ModActionKind,
    OutboundAction,
};
use crate::spotify::SpotifyHandle;
use crate::theme::{DesignPack, hex_to_color};
use crate::tiktok_ingest::IngestHandle;
use crate::tracker::TrackerHandle;
use crate::tts::TtsHandle;

const MAX_FEED_ITEMS: usize = 300;
const MAX_LOGS: usize = 250;
const GITHUB_URL: &str = "https://github.com/betonyx/ttl-advance";
const KOFI_URL: &str = "https://ko-fi.com/betonyx";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum DockTab {
    Chat,
    SongRequest,
    StartLive,
    OscVr,
    Moderation,
    Logs,
}

impl DockTab {
    fn title(self, lang: &str) -> &'static str {
        match self {
            Self::Chat => tr(lang, "panel.chat"),
            Self::SongRequest => tr(lang, "panel.song_req"),
            Self::StartLive => tr(lang, "panel.start_live"),
            Self::OscVr => tr(lang, "panel.osc_vr"),
            Self::Moderation => tr(lang, "panel.moderation"),
            Self::Logs => tr(lang, "panel.logs"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PrefsSection {
    General,
    DesignPacks,
    ChatColors,
    Obs,
    Spotify,
    TtsModels,
    Moderation,
    VrHud,
    Addons,
    AddonItem(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FeedStripe {
    NonFollower,
    Follower,
    Moderator,
    Streamer,
    Fanclub,
    Gift,
    Follow,
}

#[derive(Debug, Clone)]
struct FeedItem {
    stripe: FeedStripe,
    badge: String,
    username: String,
    nickname: String,
    body: String,
    can_moderate: bool,
}

/// Runtime service handles passed into [`TtlAdvanceApp`].
pub struct AppServices {
    pub event_tx: broadcast::Sender<AppEvent>,
    pub ingest: IngestHandle,
    pub bridge: BrowserBridgeHandle,
    pub obs: ObsHandle,
    pub moderation: ModerationHandle,
    pub osc: OscHandle,
    pub tracker: TrackerHandle,
    pub spotify: SpotifyHandle,
    pub tts: TtsHandle,
    pub ui_prefs: Arc<RwLock<SharedUiPrefs>>,
    pub event_bus_port: u16,
}

/// Root eframe application state.
pub struct TtlAdvanceApp {
    config: AppConfig,
    config_path: PathBuf,
    event_tx: broadcast::Sender<AppEvent>,
    event_rx: broadcast::Receiver<AppEvent>,
    ingest: IngestHandle,
    bridge: BrowserBridgeHandle,
    obs: ObsHandle,
    moderation: ModerationHandle,
    osc: OscHandle,
    tracker: TrackerHandle,
    spotify: SpotifyHandle,
    tts: TtsHandle,
    ui_prefs: Arc<RwLock<SharedUiPrefs>>,
    event_bus_port: u16,

    dock_state: DockState<DockTab>,
    design_packs: Vec<DesignPack>,
    addons: Vec<AddonManifest>,
    applied_theme_id: String,

    feed: VecDeque<FeedItem>,
    known_followers: HashSet<String>,
    logs: VecDeque<(DateTime<Utc>, String, String)>,
    chat_input: String,
    mod_log_filter: String,
    trusted_mods_input: String,
    manual_song_query: String,
    selected_song_id: Option<String>,
    ban_song_input: String,

    // Separate OS popup windows (like OBS Studio)
    show_prefs: bool,
    prefs_backup: Option<AppConfig>,
    prefs_section: PrefsSection,
    show_about: bool,
    profile_name_input: String,
    profiles: Vec<String>,
    overlay_muted: bool,
    font_language: String,
    save_error: Option<String>,
    block_target: Option<(String, String)>,
    confirm_end: bool,
    mic_request: Option<(bool, std::time::Instant)>,
    vr_hud_process: Option<std::process::Child>,
    vr_hud_stop_requested: bool,
    vr_hud_error: Option<String>,
    mic_error: bool,
    errors_only: bool,
}

impl TtlAdvanceApp {
    /// Creates the native desktop application with OBS-style menus and clean dock layout.
    #[must_use]
    pub fn new(config: AppConfig, config_path: PathBuf, services: AppServices) -> Self {
        let event_rx = services.event_tx.subscribe();
        let trusted_mods_input = config.moderation.trusted_mods.join(", ");
        let design_packs = DesignPack::all_packs(Path::new("addons"));
        let addons = discover_addons(Path::new("addons"));
        let profiles = AppConfig::list_profiles();
        let profile_name_input = config.active_profile.clone();

        Self {
            config,
            config_path,
            event_tx: services.event_tx,
            event_rx,
            ingest: services.ingest,
            bridge: services.bridge,
            obs: services.obs,
            moderation: services.moderation,
            osc: services.osc,
            tracker: services.tracker,
            spotify: services.spotify,
            tts: services.tts,
            ui_prefs: services.ui_prefs,
            event_bus_port: services.event_bus_port,
            dock_state: default_dock_layout(),
            design_packs,
            addons,
            applied_theme_id: String::new(),
            feed: VecDeque::with_capacity(MAX_FEED_ITEMS),
            known_followers: HashSet::new(),
            logs: VecDeque::with_capacity(MAX_LOGS),
            chat_input: String::new(),
            mod_log_filter: String::new(),
            trusted_mods_input,
            manual_song_query: String::new(),
            selected_song_id: None,
            ban_song_input: String::new(),
            show_prefs: false,
            prefs_backup: None,
            prefs_section: PrefsSection::General,
            show_about: false,
            profile_name_input,
            profiles,
            overlay_muted: false,
            font_language: String::new(),
            save_error: None,
            block_target: None,
            confirm_end: false,
            mic_request: None,
            vr_hud_process: None,
            vr_hud_stop_requested: false,
            vr_hud_error: None,
            mic_error: false,
            errors_only: false,
        }
    }

    fn apply_theme_if_needed(&mut self, ctx: &egui::Context) {
        if self.font_language != self.config.language || self.font_language.is_empty() {
            crate::theme::install_chat_fallback_fonts(ctx, &self.config.language);
            self.font_language.clone_from(&self.config.language);
            if let Ok(mut prefs) = self.ui_prefs.write() {
                prefs.language.clone_from(&self.config.language);
            }
        }
        if self.applied_theme_id == self.config.theme {
            return;
        }
        if let Some(pack) = self
            .design_packs
            .iter()
            .find(|p| p.id == self.config.theme)
            .or_else(|| self.design_packs.first())
        {
            pack.apply(ctx);
            if let Ok(mut prefs) = self.ui_prefs.write() {
                prefs.theme = Some(pack.clone());
            }
            self.applied_theme_id = self.config.theme.clone();
        }
    }

    fn stripe_color(&self, s: FeedStripe) -> Color32 {
        let c = &self.config.chat_colors;
        match s {
            FeedStripe::NonFollower => hex_to_color(&c.non_follower),
            FeedStripe::Follower => hex_to_color(&c.follower),
            FeedStripe::Moderator => hex_to_color(&c.moderator),
            FeedStripe::Streamer => hex_to_color(&c.streamer),
            FeedStripe::Fanclub => hex_to_color(&c.fanclub),
            FeedStripe::Gift => hex_to_color(&c.gift),
            FeedStripe::Follow => hex_to_color(&c.follow),
        }
    }

    fn push_feed(&mut self, item: FeedItem) {
        if self.feed.len() >= MAX_FEED_ITEMS {
            self.feed.pop_front();
        }
        self.feed.push_back(item);
    }

    fn push_log(&mut self, level: &str, message: String) {
        if self.logs.len() >= MAX_LOGS {
            self.logs.pop_front();
        }
        self.logs.push_back((Utc::now(), level.to_owned(), message));
    }

    fn drain_events(&mut self) {
        while let Ok(ev) = self.event_rx.try_recv() {
            match ev {
                AppEvent::Chat(msg) => {
                    self.maybe_handle_mod_command(&msg);
                    let is_me = !self.config.tiktok_handle.is_empty()
                        && msg
                            .username
                            .eq_ignore_ascii_case(self.config.tiktok_handle.trim_start_matches('@'));
                    let (stripe, badge) = if is_me {
                        (FeedStripe::Streamer, "[ME]".to_owned())
                    } else if msg.is_moderator {
                        (FeedStripe::Moderator, "[MOD]".to_owned())
                    } else if self
                        .known_followers
                        .contains(&msg.username.to_ascii_lowercase())
                    {
                        (FeedStripe::Follower, String::new())
                    } else {
                        (FeedStripe::NonFollower, String::new())
                    };
                    self.push_feed(FeedItem {
                        stripe,
                        badge,
                        username: msg.username,
                        nickname: msg.nickname,
                        body: msg.text,
                        can_moderate: !is_me && !msg.is_moderator,
                    });
                }
                AppEvent::Gift(gift) => {
                    let total = gift.coins.saturating_mul(gift.repeat_count.max(1));
                    let body = format!("sent {}x {} ({} coins)", gift.repeat_count, gift.gift_name, total);
                    self.push_log("gift", format!("@{} {body}", gift.username));
                    self.push_feed(FeedItem {
                        stripe: FeedStripe::Gift,
                        badge: "[GIFT]".to_owned(),
                        username: gift.username,
                        nickname: gift.nickname,
                        body,
                        can_moderate: false,
                    });
                }
                AppEvent::Follow { username, nickname, .. } => {
                    self.known_followers.insert(username.to_ascii_lowercase());
                    self.push_log("follow", format!("@{username} followed"));
                    self.push_feed(FeedItem {
                        stripe: FeedStripe::Follow,
                        badge: "[FOLLOW]".to_owned(),
                        username,
                        nickname,
                        body: "followed you!".to_owned(),
                        can_moderate: false,
                    });
                }
                AppEvent::Subscribe { username, nickname, .. } => {
                    self.push_log("sub", format!("@{username} subscribed"));
                    self.push_feed(FeedItem {
                        stripe: FeedStripe::Fanclub,
                        badge: "[SUB]".to_owned(),
                        username,
                        nickname,
                        body: "subscribed!".to_owned(),
                        can_moderate: false,
                    });
                }
                AppEvent::GoalReached { label, target, .. } => {
                    self.push_log("goal", format!("GOAL REACHED: {label} ({target})"));
                }
                AppEvent::SystemNotice { level, message } => {
                    self.push_log(&level, message);
                }
                AppEvent::TtsAbort => {
                    self.push_log("tts", "Speech stopped.".to_owned());
                }
                _ => {}
            }
        }
    }

    fn maybe_handle_mod_command(&mut self, msg: &ChatMessage) {
        let Some(parsed) = parse_mod_command(&msg.text) else {
            return;
        };
        if !self.config.moderation.is_trusted_mod(
            &msg.user_id,
            &msg.username,
            msg.is_moderator,
        ) {
            return;
        }
        if parsed.kind == ModActionKind::Ban && !self.config.moderation.allow_mod_ban {
            self.push_log(
                "warn",
                format!("Blocked !ban from @{} (Option B disabled in Preferences).", msg.username),
            );
            return;
        }
        let _ = self.moderation.try_enqueue(OutboundAction::Mod {
            kind: parsed.kind,
            target_nickname: self.recent_viewer_nickname(&parsed.target_username),
            target_username: parsed.target_username,
            actor: msg.username.clone(),
            reason: parsed.reason,
            announce_in_chat: self.config.moderation.announce_mod_actions,
        });
    }

    fn render_vr_hud_layout(&mut self, ui: &mut Ui) {
        let layout = &mut self.config.vr_hud;
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            changed |= ui.add(
                egui::DragValue::new(&mut layout.text_size).range(18..=26).prefix("Text size "),
            ).changed();
            changed |= ui.add(
                egui::DragValue::new(&mut layout.rows).range(2..=12).prefix("Rows "),
            ).changed();
            changed |= ui.add(
                egui::Slider::new(&mut layout.opacity, 20..=100).suffix("%").text("Opacity"),
            ).changed();
            changed |= ui.add(
                egui::Slider::new(&mut layout.scale, 60..=160).suffix("%").text("Physical size"),
            ).changed();
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Default attachment");
            for (mode, label) in [
                ("left_hand", "Left hand"),
                ("right_hand", "Right hand"),
                ("torso", "Torso"),
                ("world", "World"),
                ("hmd", "Headset"),
            ] {
                let selected = match layout.attach.as_str() {
                    "left" | "left_inner" => "left_hand",
                    "right" | "right_inner" => "right_hand",
                    other => other,
                };
                if ui.selectable_label(selected == mode, label).clicked() {
                    layout.attach = mode.to_owned();
                    changed = true;
                }
            }
        });
        if changed && let Ok(mut prefs) = self.ui_prefs.write() {
            prefs.vr_hud = layout.clone();
        }
    }

    fn launch_vr_hud(&mut self) -> std::io::Result<()> {
        let current_dir = std::env::current_dir()?;
        let relative_script = Path::new("addons/steamvr-hud/steamvr_hud.py");
        let directory = if current_dir.join(relative_script).is_file() {
            current_dir
        } else {
            std::env::current_exe()?
                .parent()
                .ok_or_else(|| std::io::Error::other("Cannot locate the TTL ADVANCE folder"))?
                .to_owned()
        };
        if !directory.join(relative_script).is_file() {
            return Err(std::io::Error::other("Cannot find addons/steamvr-hud/steamvr_hud.py"));
        }
        let log = std::fs::File::create("steamvr_hud.log")?;
        let rows = self.config.vr_hud.rows.to_string();
        let opacity = self.config.vr_hud.opacity.to_string();
        let panel_scale = self.config.vr_hud.scale.to_string();
        let api = format!("http://127.0.0.1:{}", self.event_bus_port);
        for python in ["python", "py"] {
            let mut cmd = std::process::Command::new(python);
            cmd.current_dir(&directory)
                .env("TTL_API_BASE", &api)
                .env("PYTHONUTF8", "1")
                .arg("-u")
                .arg(relative_script)
                .args([
                    "--rows", &rows,
                    "--attach", &self.config.vr_hud.attach,
                    "--opacity", &opacity,
                    "--scale", &panel_scale,
                ])
                .stdout(log.try_clone()?)
                .stderr(log.try_clone()?);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt as _;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            match cmd.spawn() {
                Ok(child) => {
                    self.vr_hud_process = Some(child);
                    self.vr_hud_stop_requested = false;
                    self.vr_hud_error = None;
                    return Ok(());
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => return Err(err),
            }
        }
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "Python was not found on PATH"))
    }

    fn stop_vr_hud(&mut self) {
        if let Some(child) = self.vr_hud_process.as_mut() {
            match child.kill() {
                Ok(()) => self.vr_hud_stop_requested = true,
                Err(err) => self.vr_hud_error = Some(format!("Could not stop SteamVR HUD: {err}")),
            }
        }
    }

    fn poll_vr_hud(&mut self) {
        let Some(child) = self.vr_hud_process.as_mut() else { return };
        let error = match child.try_wait() {
            Ok(None) => return,
            Ok(Some(status)) if status.success() || self.vr_hud_stop_requested => None,
            Ok(Some(status)) => {
                let log = std::fs::read_to_string("steamvr_hud.log").unwrap_or_default();
                let detail = log.lines().rev().find(|line| {
                    !line.trim().is_empty() && !line.starts_with("Live events disconnected")
                });
                Some(detail.map_or_else(|| format!("HUD exited ({status})"), str::to_owned))
            }
            Err(err) => Some(format!("Could not check the HUD process: {err}")),
        };
        self.vr_hud_process = None;
        if let Some(error) = error {
            self.push_log("error", format!("SteamVR HUD: {error}"));
            self.vr_hud_error = Some(error);
        }
    }

    fn recent_viewer_nickname(&self, username: &str) -> Option<String> {
        self.feed
            .iter()
            .rev()
            .find(|item| {
                item.username.eq_ignore_ascii_case(username.trim_start_matches('@'))
                    && !item.nickname.is_empty()
            })
            .map(|item| item.nickname.clone())
    }

    fn submit_chat_input(&mut self) {
        let trimmed = self.chat_input.trim().to_owned();
        if trimmed.is_empty() {
            return;
        }

        let action = if let Some(parsed) = parse_mod_command(&trimmed) {
            OutboundAction::Mod {
                kind: parsed.kind,
                target_nickname: self.recent_viewer_nickname(&parsed.target_username),
                target_username: parsed.target_username,
                actor: "streamer".to_owned(),
                reason: parsed.reason,
                announce_in_chat: self.config.moderation.announce_streamer_actions,
            }
        } else {
            OutboundAction::SendChat { text: trimmed }
        };
        match self.moderation.try_enqueue(action) {
            Ok(()) => self.chat_input.clear(),
            Err(err) => self.push_log("error", format!("Could not queue TikTok action: {err}")),
        }
    }

    fn sync_and_save_profile(&mut self, name: &str) -> bool {
        self.config.moderation.trusted_mods = self
            .trusted_mods_input
            .split(',')
            .map(|s| s.trim().trim_start_matches('@').to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        self.config.moderation.write_cooldown_ms = self.config.moderation.clamped_cooldown_ms();
        if let Err(err) = self.config.save_profile(name) {
            let message = format!("Profile save failed: {err}. Check the folder and retry.");
            self.push_log("error", message.clone());
            self.save_error = Some(message);
            return false;
        }
        self.save_error = None;
        self.spotify.update_config(self.config.spotify.clone());
        self.tts.update_config(self.config.tts.clone());
        self.osc.update_config(self.config.osc.clone());
        self.obs.set_mic_source(self.config.obs.mic_source.clone());
        if let Ok(mut g) = self.ui_prefs.write() {
            g.chat_colors = self.config.chat_colors.clone();
            g.vr_hud = self.config.vr_hud.clone();
            g.tiktok_handle = self.config.tiktok_handle.clone();
        }
        self.profiles = AppConfig::list_profiles();
        self.profile_name_input = self.config.active_profile.clone();
        self.push_log("info", format!("Saved profile '{name}'."));
        true
    }

    fn load_named_profile(&mut self, name: &str) {
        match AppConfig::load_profile(name) {
            Ok(loaded) => {
                self.config = loaded;
                self.trusted_mods_input = self.config.moderation.trusted_mods.join(", ");
                self.profile_name_input = self.config.active_profile.clone();
                self.applied_theme_id.clear();
                self.osc.update_config(self.config.osc.clone());
                self.spotify.update_config(self.config.spotify.clone());
                self.tts.update_config(self.config.tts.clone());
                self.obs.set_mic_source(self.config.obs.mic_source.clone());
                if let Ok(mut prefs) = self.ui_prefs.write() {
                    prefs.chat_colors = self.config.chat_colors.clone();
                    prefs.vr_hud = self.config.vr_hud.clone();
                    prefs.tiktok_handle.clone_from(&self.config.tiktok_handle);
                }
                let _ = self.config.save(&self.config_path);
                self.push_log("info", format!("Loaded profile '{}'.", self.config.active_profile));
            }
            Err(err) => self.push_log("error", format!("Failed to load profile: {err}")),
        }
    }

    fn is_tab_open(&self, target: DockTab) -> bool {
        self.dock_state.find_tab(&target).is_some()
    }

    fn toggle_tab(&mut self, target: DockTab) {
        if let Some(pos) = self.dock_state.find_tab(&target) {
            self.dock_state.remove_tab(pos);
        } else {
            self.dock_state.push_to_focused_leaf(target);
        }
    }

    fn render_menu_bar(&mut self, ctx: &egui::Context) {
        let lang = self.config.language.clone();
        let port = self.event_bus_port;

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button(tr(&lang, "menu.file"), |ui| {
                    if ui.button(tr(&lang, "file.prefs")).clicked() {
                        self.open_preferences(self.prefs_section.clone());
                        ui.close_menu();
                    }
                    if ui.button(tr(&lang, "file.studio")).clicked() {
                        let _ = open::that(format!("http://127.0.0.1:{port}/editor"));
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(tr(&lang, "file.save")).clicked() {
                        let active = self.config.active_profile.clone();
                        self.sync_and_save_profile(&active);
                        ui.close_menu();
                    }
                    ui.menu_button("Load Profile", |ui| {
                        let names = self.profiles.clone();
                        for name in names {
                            let active = name == self.config.active_profile;
                            if ui.selectable_label(active, &name).clicked() {
                                self.load_named_profile(&name);
                                ui.close_menu();
                            }
                        }
                    });
                    if ui.button(tr(&lang, "file.save_as")).clicked() {
                        self.open_preferences(PrefsSection::General);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(tr(&lang, "file.exit")).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button(tr(&lang, "menu.view"), |ui| {
                    egui::gui_zoom::zoom_menu_buttons(ui);
                    ui.separator();
                    ui.checkbox(
                        &mut self.config.show_status_bar,
                        tr(&lang, "view.status_bar"),
                    );
                    if ui.button(tr(&lang, "view.reset_layout")).clicked() {
                        self.dock_state = default_dock_layout();
                        ui.close_menu();
                    }
                });

                ui.menu_button(tr(&lang, "menu.panels"), |ui| {
                    ui.weak("Ctrl+1 through Ctrl+6 to open and focus");
                    for tab in [
                        DockTab::Chat,
                        DockTab::SongRequest,
                        DockTab::StartLive,
                        DockTab::OscVr,
                        DockTab::Moderation,
                        DockTab::Logs,
                    ] {
                        let mut open = self.is_tab_open(tab);
                        if ui.checkbox(&mut open, tab.title(&lang)).changed() {
                            self.toggle_tab(tab);
                        }
                    }
                });

                ui.menu_button(tr(&lang, "menu.help"), |ui| {
                    if ui.button("GitHub").clicked() {
                        let _ = open::that(GITHUB_URL);
                        ui.close_menu();
                    }
                    if ui.button("Ko-fi").clicked() {
                        let _ = open::that(KOFI_URL);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("About TTL ADVANCE").clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.weak(format!("Profile: {}", self.config.active_profile));
                });
            });
        });
    }

    fn render_status_bar(&self, ctx: &egui::Context) {
        if !self.config.show_status_bar {
            return;
        }
        egui::TopBottomPanel::bottom("obs_status_bar").show(ctx, |ui| {
            let obs = self.obs.telemetry();
            let music = self.spotify.snapshot();
            let ingest_st = self.ingest.status();

            ui.horizontal_wrapped(|ui| {
                let (lbl, col) = if obs.connected && obs.streaming {
                    (
                        format!("OBS: LIVE {}", obs.stream_timecode),
                        ui.visuals().hyperlink_color,
                    )
                } else if obs.connected {
                    ("OBS: CONNECTED".to_owned(), crate::theme::ready(ui))
                } else {
                    ("OBS: OFFLINE".to_owned(), ui.visuals().text_color())
                };
                ui.label(RichText::new(lbl).color(col).strong());
                ui.separator();
                ui.label(format!("{:.0} kbps", obs.output_bitrate_kbps));
                ui.separator();
                ui.label(format!("{:.1} FPS", obs.fps));
                if let Some(scene) = &obs.current_scene {
                    ui.separator();
                    ui.label(format!("Scene: {scene}"));
                }
                ui.separator();
                let sp_col = if music.connected {
                    crate::theme::ready(ui)
                } else {
                    ui.visuals().text_color()
                };
                ui.label(
                    RichText::new(format!("Spotify: {}", if music.connected { "ON" } else { "OFF" }))
                        .color(sp_col),
                );
                ui.separator();
                let (live_txt, live_col) = match ingest_st {
                    IngestStatus::Connected { handle, .. } => {
                        (format!("TikTok: @{handle}"), crate::theme::ready(ui))
                    }
                    IngestStatus::Connecting { .. } => {
                        ("TikTok: connecting…".to_owned(), ui.visuals().text_color())
                    }
                    IngestStatus::Error { .. } => {
                        ("TikTok: error".to_owned(), ui.visuals().error_fg_color)
                    }
                    IngestStatus::Disconnected => ("TikTok: offline".to_owned(), ui.visuals().text_color()),
                };
                ui.label(RichText::new(live_txt).color(live_col));
            });
        });
    }

    fn open_preferences(&mut self, section: PrefsSection) {
        if !self.show_prefs {
            self.prefs_backup = Some(self.config.clone());
        }
        self.prefs_section = section;
        self.show_prefs = true;
    }

    fn cancel_preferences(&mut self) {
        if let Some(prev) = self.prefs_backup.take() {
            self.config = prev;
            self.trusted_mods_input = self.config.moderation.trusted_mods.join(", ");
            self.applied_theme_id.clear();
            if let Ok(mut g) = self.ui_prefs.write() {
                g.chat_colors = self.config.chat_colors.clone();
                g.vr_hud = self.config.vr_hud.clone();
                g.tiktok_handle = self.config.tiktok_handle.clone();
            }
        }
        self.save_error = None;
        self.show_prefs = false;
    }

    fn render_preferences_viewport(&mut self, ctx: &egui::Context) {
        if !self.show_prefs {
            return;
        }
        let lang = self.config.language.clone();
        let title = tr(&lang, "prefs.title").to_owned();
        let viewport_id = egui::ViewportId::from_hash_of("ttl_prefs_viewport");
        let builder = egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([800.0, 560.0])
            .with_min_inner_size([620.0, 420.0])
            .with_resizable(true);

        let mut cancel_requested = false;
        let mut save_requested = false;
        ctx.show_viewport_immediate(viewport_id, builder, |vp_ctx, _class| {
            if vp_ctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape))
            {
                cancel_requested = true;
            }

            // Bottom action bar (Save & Close / Cancel)
            egui::TopBottomPanel::bottom("prefs_footer").show(vp_ctx, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if let Some(error) = &self.save_error {
                        ui.colored_label(ui.visuals().error_fg_color, error);
                    } else {
                        ui.weak("Esc to cancel");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Save & Close").clicked() {
                            save_requested = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel_requested = true;
                        }
                    });
                });
                ui.add_space(2.0);
            });

            // Clean fixed-width left sidebar (zero overlap!)
            egui::SidePanel::left("prefs_sidebar")
                .exact_width(190.0)
                .resizable(false)
                .show(vp_ctx, |ui| {
                    egui::ScrollArea::vertical().id_salt("prefs_nav").show(ui, |ui| {
                        ui.add_space(6.0);
                        for (sec, label) in [
                            (PrefsSection::General, "General & Language"),
                            (PrefsSection::DesignPacks, "Design Packs"),
                            (PrefsSection::ChatColors, "Chat Side Colors"),
                            (PrefsSection::Obs, "OBS Studio"),
                            (PrefsSection::Spotify, "Spotify Premium"),
                            (PrefsSection::TtsModels, "TTS & Voice Models"),
                            (PrefsSection::Moderation, "Moderation"),
                            (PrefsSection::VrHud, "VR HUD"),
                            (PrefsSection::Addons, "Addons"),
                        ] {
                            let active = self.prefs_section == sec;
                            if ui
                                .add_sized(
                                    [ui.available_width(), 26.0],
                                    egui::SelectableLabel::new(active, label),
                                )
                                .clicked()
                            {
                                self.prefs_section = sec;
                            }
                        }
                        if !self.addons.is_empty() {
                            ui.add_space(6.0);
                            ui.separator();
                            ui.weak("Installed Addons:");
                            for a in &self.addons {
                                let sec = PrefsSection::AddonItem(a.id.clone());
                                let active = self.prefs_section == sec;
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 24.0],
                                        egui::SelectableLabel::new(active, &a.name),
                                    )
                                    .clicked()
                                {
                                    self.prefs_section = sec;
                                }
                            }
                        }
                    });
                });

            // Scrollable right content pane
            egui::CentralPanel::default().show(vp_ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("prefs_body")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(4.0);
                        self.render_prefs_body(ui);
                    });
            });
        });

        if save_requested {
            let active = self.config.active_profile.clone();
            if self.sync_and_save_profile(&active) {
                self.prefs_backup = None;
                self.show_prefs = false;
            }
        } else if cancel_requested {
            self.cancel_preferences();
        }
    }

    fn render_prefs_body(&mut self, ui: &mut Ui) {
        match self.prefs_section.clone() {
            PrefsSection::General => {
                ui.heading("General & Language");
                ui.separator();
                ui.strong("TikTok Channel");
                ui.horizontal(|ui| {
                    ui.label("@Handle:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.config.tiktok_handle)
                            .desired_width(240.0),
                    );
                });

                ui.add_space(10.0);
                ui.strong("Language");
                ui.horizontal_wrapped(|ui| {
                    for &(code, label) in LANGUAGES {
                        if ui
                            .selectable_label(self.config.language == code, label)
                            .clicked()
                        {
                            self.config.language = code.to_owned();
                        }
                    }
                });

                ui.add_space(10.0);
                ui.separator();
                ui.strong("Configuration Profiles (Save / Load / Save As / Rename)");
                ui.horizontal(|ui| {
                    ui.label("Profile Name:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.profile_name_input)
                            .desired_width(220.0),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Save").clicked() {
                        let n = self.config.active_profile.clone();
                        self.sync_and_save_profile(&n);
                    }
                    if ui.button("Save As").clicked() {
                        let n = self.profile_name_input.clone();
                        self.sync_and_save_profile(&n);
                    }
                    if ui.button("Rename").clicked() {
                        let old = self.config.active_profile.clone();
                        let new_n = self.profile_name_input.clone();
                        if let Err(err) = self.config.rename_profile(&old, &new_n) {
                            self.push_log("error", format!("Rename failed: {err}"));
                        } else {
                            self.profiles = AppConfig::list_profiles();
                            self.push_log("info", format!("Renamed profile '{old}' -> '{new_n}'."));
                        }
                    }
                });
                ui.add_space(6.0);
                ui.weak("Saved Profiles:");
                let names = self.profiles.clone();
                for name in names {
                    ui.horizontal(|ui| {
                        ui.label(&name);
                        if ui.button("Load").clicked() {
                            self.load_named_profile(&name);
                        }
                    });
                }
            }
            PrefsSection::DesignPacks => {
                ui.heading("Design Packs");
                ui.separator();
                ui.weak("Choose a built-in Design Pack or drop custom packs in addons/<name>/theme.toml:");
                ui.add_space(6.0);
                for pack in self.design_packs.clone() {
                    let active = self.config.theme == pack.id;
                    if ui
                        .add_sized(
                            [260.0, 28.0],
                            egui::SelectableLabel::new(active, &pack.name),
                        )
                        .clicked()
                    {
                        self.config.theme = pack.id;
                        self.applied_theme_id.clear();
                    }
                }
                ui.add_space(8.0);
                if ui.button("Reload Addon Themes (addons/*/theme.toml)").clicked() {
                    self.design_packs = DesignPack::all_packs(Path::new("addons"));
                }
            }
            PrefsSection::ChatColors => {
                ui.heading("Chat Side-Stripe Colors");
                ui.separator();
                ui.weak("Accent bar on the left side of each comment card only (text stays crisp):");
                ui.add_space(6.0);
                let c = &mut self.config.chat_colors;
                egui::Grid::new("chat_colors_grid")
                    .num_columns(3)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        for (lbl, val) in [
                            ("Non-Follower Comment", &mut c.non_follower),
                            ("Follower Comment", &mut c.follower),
                            ("Moderator [MOD]", &mut c.moderator),
                            ("Streamer [ME]", &mut c.streamer),
                            ("Fanclub / Sub", &mut c.fanclub),
                            ("Gift / Donation", &mut c.gift),
                            ("Follow Event", &mut c.follow),
                        ] {
                            ui.colored_label(hex_to_color(val), "■");
                            ui.label(lbl);
                            ui.add(egui::TextEdit::singleline(val).desired_width(96.0));
                            ui.end_row();
                        }
                    });
            }
            PrefsSection::Obs => {
                ui.heading("OBS Studio (obs-websocket v5)");
                ui.separator();
                egui::Grid::new("obs_prefs_grid")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Host:");
                        ui.add(egui::TextEdit::singleline(&mut self.config.obs.host).desired_width(220.0));
                        ui.end_row();

                        ui.label("Port:");
                        ui.add(egui::DragValue::new(&mut self.config.obs.port).range(1..=65535));
                        ui.end_row();

                        ui.label("Password:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.config.obs.password)
                                .password(true)
                                .desired_width(220.0),
                        );
                        ui.end_row();

                        ui.label("Mic Source:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.config.obs.mic_source)
                                .hint_text("e.g. Mic/Aux, Virtual Desktop, K3")
                                .desired_width(220.0),
                        );
                        ui.end_row();
                    });
                let obs_inputs = self.obs.telemetry().inputs;
                if !obs_inputs.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.weak("Detected OBS Inputs:");
                        for inp in &obs_inputs {
                            let active = self.config.obs.mic_source.eq_ignore_ascii_case(inp);
                            if ui.selectable_label(active, inp).clicked() {
                                self.config.obs.mic_source = inp.clone();
                                self.obs.set_mic_source(inp.clone());
                            }
                        }
                    });
                }
                ui.add_space(6.0);
                ui.checkbox(&mut self.config.obs.auto_connect, "Auto-connect on startup");
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Connect OBS").clicked() {
                        self.obs.connect(self.config.obs.clone());
                    }
                    if ui.button("Disconnect OBS").clicked() {
                        self.obs.disconnect();
                    }
                    ui.weak("Stream controls are in Live Controls.");
                });
                let obs = self.obs.telemetry();
                if !obs.scenes.is_empty() {
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Scenes:");
                        for scene in &obs.scenes {
                            let active = obs.current_scene.as_deref() == Some(scene.as_str());
                            if ui.selectable_label(active, scene).clicked() {
                                self.obs.set_scene(scene.clone());
                            }
                        }
                    });
                }
            }
            PrefsSection::Spotify => {
                ui.heading("Spotify Premium & Song Rules");
                ui.separator();
                if self.config.spotify.redirect_uri.trim().is_empty() {
                    self.config.spotify.redirect_uri =
                        format!("http://127.0.0.1:{}/api/spotify/callback", self.event_bus_port);
                }

                egui::Grid::new("spotify_auth_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Client ID:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.config.spotify.client_id)
                                .desired_width(340.0),
                        );
                        ui.end_row();

                        ui.label("Client Secret:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.config.spotify.client_secret)
                                .password(true)
                                .desired_width(340.0),
                        );
                        ui.end_row();

                        ui.label("Redirect URI:");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.config.spotify.redirect_uri)
                                    .desired_width(280.0),
                            );
                            if ui.button("Copy").clicked() {
                                ui.ctx().copy_text(self.config.spotify.redirect_uri.clone());
                                self.push_log("info", "Copied Spotify Redirect URI.".to_owned());
                            }
                        });
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Connect Spotify OAuth").clicked() {
                        self.spotify.update_config(self.config.spotify.clone());
                        let url = SpotifyHandle::auth_url(
                            &self.config.spotify.client_id,
                            &self.config.spotify.redirect_uri,
                        );
                        let _ = open::that(&url);
                    }
                    ui.weak("Register the Redirect URI above in your Spotify Developer Dashboard.");
                });

                ui.add_space(10.0);
                ui.separator();
                ui.strong("Viewer Song Request Rules (Streamer is always unlimited)");
                ui.horizontal(|ui| {
                    ui.label("Commands (comma-separated):");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.config.spotify.command)
                            .desired_width(200.0),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.config.spotify.gifts_only, "Gifts Only");
                    ui.checkbox(&mut self.config.spotify.block_explicit, "Block Explicit");
                    ui.checkbox(&mut self.config.spotify.no_duplicates, "No Duplicates");
                    ui.checkbox(&mut self.config.spotify.no_stream_repeats, "No Stream Repeats");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Max/Viewer:");
                    ui.add(egui::DragValue::new(&mut self.config.spotify.max_songs_per_user).range(1..=20));
                    ui.label("Max Secs (0=∞):");
                    ui.add(egui::DragValue::new(&mut self.config.spotify.max_duration_secs).range(0..=3600));
                    ui.label("Min Activity:");
                    ui.add(egui::DragValue::new(&mut self.config.spotify.min_participation_score).range(0..=50));
                    ui.label("Still Watching (min):");
                    ui.add(egui::DragValue::new(&mut self.config.spotify.still_watching_minutes).range(1..=60));
                });

                ui.add_space(10.0);
                ui.separator();
                ui.strong("Banned Songs");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.ban_song_input)
                            .hint_text("Song title or Spotify URI…")
                            .desired_width(280.0),
                    );
                    if ui.button("+ Ban Song").clicked() && !self.ban_song_input.trim().is_empty() {
                        let entry = self.ban_song_input.trim().to_owned();
                        self.ban_song_input.clear();
                        if !self
                            .config
                            .spotify
                            .banned_songs
                            .iter()
                            .any(|b| b.eq_ignore_ascii_case(&entry))
                        {
                            self.config.spotify.banned_songs.push(entry);
                            self.spotify.update_config(self.config.spotify.clone());
                        }
                    }
                });
                if self.config.spotify.banned_songs.is_empty() {
                    ui.weak("No banned songs.");
                } else {
                    let mut remove_idx = None;
                    for (i, song) in self.config.spotify.banned_songs.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("• {song}"));
                            if ui.small_button("Remove").clicked() {
                                remove_idx = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove_idx {
                        self.config.spotify.banned_songs.remove(i);
                        self.spotify.update_config(self.config.spotify.clone());
                    }
                }
            }
            PrefsSection::TtsModels => {
                ui.heading("TTS & Neural Voice Models");
                ui.separator();
                ui.weak("Audio plays inside your OBS Browser Source (zero virtual audio devices).");
                ui.add_space(6.0);

                ui.strong("Voice Model Engine");
                for (id, label, desc) in [
                    (
                        "browser",
                        "Browser Web Speech (OBS Built-in)",
                        "Zero install, lowest RAM/CPU, instant <10ms hard mute.",
                    ),
                    (
                        "edge_tts",
                        "Edge-TTS Neural (Cloud / 0 GPU)",
                        "Natural neural voices via addons/ai-tts-edge/ai_tts.py.",
                    ),
                    (
                        "piper_onnx",
                        "Piper ONNX (Local Offline Neural)",
                        "Fast local CPU neural voice model (.onnx + .onnx.json).",
                    ),
                    (
                        "custom_addon",
                        "Custom Voice Addon (HTTP / Local API)",
                        "Any external addon (Kokoro, RVC, ElevenLabs, Coqui) posting to /api/control/tts-speak.",
                    ),
                ] {
                    let active = self.config.tts.engine == id;
                    if ui.selectable_label(active, RichText::new(label).strong()).clicked() {
                        self.config.tts.engine = id.to_owned();
                    }
                    ui.weak(format!("   {desc}"));
                    ui.add_space(4.0);
                }

                ui.separator();
                egui::Grid::new("tts_model_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Voice / Model Name:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.config.tts.voice)
                                .hint_text("e.g. es-MX-DaliaNeural or en-US-AriaNeural")
                                .desired_width(280.0),
                        );
                        ui.end_row();

                        if self.config.tts.engine == "piper_onnx"
                            || self.config.tts.engine == "custom_addon"
                        {
                            ui.label("Local Model Path:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.config.tts.model_path)
                                    .hint_text("addons/voices/model.onnx")
                                    .desired_width(280.0),
                            );
                            ui.end_row();
                        }

                        ui.label("Speed / Rate:");
                        ui.add(egui::Slider::new(&mut self.config.tts.rate, 0.5..=2.0));
                        ui.end_row();
                    });
            }
            PrefsSection::Moderation => {
                ui.heading("Moderation & Main-Account Safety");
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Trusted Mods (comma-separated):");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.trusted_mods_input)
                            .desired_width(280.0),
                    );
                });
                ui.add_space(6.0);
                ui.checkbox(
                    &mut self.config.moderation.allow_mod_ban,
                    "Allow trusted moderators to run @user !ban (Option B — OFF by default)",
                );
                ui.checkbox(
                    &mut self.config.moderation.announce_streamer_actions,
                    "Optional: post chat notice on streamer Mute/Ban",
                );
                ui.checkbox(
                    &mut self.config.moderation.announce_mod_actions,
                    "Optional: post chat notice on moderator Mute/Ban",
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Write Cooldown (ms, min 2000):");
                    ui.add(
                        egui::DragValue::new(&mut self.config.moderation.write_cooldown_ms)
                            .range(2000..=15000),
                    );
                });
            }
            PrefsSection::VrHud => {
                ui.heading("SteamVR HUD");
                self.render_vr_hud_layout(ui);
                ui.weak("The default attachment applies the next time you launch the HUD.");
                ui.weak("Hold Grab panel to reposition. Headset keeps a fixed distance.");
            }
            PrefsSection::Addons => {
                ui.heading("Installed Addons");
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Open Addons Folder").clicked() {
                        let _ = open::that("addons");
                    }
                    if ui.button("Rescan Addons").clicked() {
                        self.addons = discover_addons(Path::new("addons"));
                    }
                });
                ui.add_space(8.0);
                for a in &self.addons {
                    ui.label(format!(
                        "• {} (v{}, {}) — permissions: {:?}",
                        a.name, a.version, a.kind, a.permissions
                    ));
                }
            }
            PrefsSection::AddonItem(id) => {
                if let Some(a) = self.addons.iter().find(|x| x.id == id) {
                    ui.heading(&a.name);
                    ui.separator();
                    ui.label(format!("ID: {} | Version: {} | Kind: {}", a.id, a.version, a.kind));
                    ui.label(format!("Entry: {}", a.entry.as_deref().unwrap_or("-")));
                    ui.label(format!("Permissions: {:?}", a.permissions));
                    if a.id == "steamvr-hud" && ui.button("VR HUD settings").clicked() {
                        self.prefs_section = PrefsSection::VrHud;
                    }
                    ui.add_space(8.0);
                    if ui.button("Open Addon Folder").clicked() {
                        let _ = open::that(Path::new("addons").join(&a.id));
                    }
                }
            }
        }
    }

    fn render_about_viewport(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let viewport_id = egui::ViewportId::from_hash_of("ttl_about_viewport");
        let builder = egui::ViewportBuilder::default()
            .with_title("About TTL ADVANCE")
            .with_inner_size([420.0, 190.0])
            .with_resizable(false);

        let mut close_requested = false;
        ctx.show_viewport_immediate(viewport_id, builder, |vp_ctx, _class| {
            if vp_ctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape))
            {
                close_requested = true;
            }
            egui::CentralPanel::default().show(vp_ctx, |ui| {
                ui.add_space(8.0);
                ui.heading("TTL ADVANCE (MIT License)");
                ui.add_space(4.0);
                ui.label("Lightweight, modular TikTok Live companion for OBS Studio.");
                ui.weak("Built with Rust, egui_dock, Tokio, and Local Web Overlay Studio.");
                ui.add_space(16.0);
                if ui.button("Close").clicked() {
                    close_requested = true;
                }
            });
        });

        if close_requested {
            self.show_about = false;
        }
    }
}

impl eframe::App for TtlAdvanceApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme_if_needed(ctx);
        self.drain_events();
        self.poll_vr_hud();
        if !self.show_prefs && self.block_target.is_none() {
            for (key, tab) in [
                (egui::Key::Num1, DockTab::Chat),
                (egui::Key::Num2, DockTab::SongRequest),
                (egui::Key::Num3, DockTab::StartLive),
                (egui::Key::Num4, DockTab::OscVr),
                (egui::Key::Num5, DockTab::Moderation),
                (egui::Key::Num6, DockTab::Logs),
            ] {
                if ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, key)) {
                    if !self.is_tab_open(tab) {
                        self.toggle_tab(tab);
                    }
                    if let Some((surface, node, index)) = self.dock_state.find_tab(&tab) {
                        self.dock_state.set_active_tab((surface, node, index));
                        self.dock_state.set_focused_node_and_surface((surface, node));
                    }
                }
            }
        }
        self.render_menu_bar(ctx);
        self.render_status_bar(ctx);
        if !self.show_prefs && self.save_error.is_some() {
            egui::TopBottomPanel::top("save_error").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(ui.visuals().error_fg_color, self.save_error.as_deref().unwrap_or_default());
                    if ui.button("Retry").clicked() {
                        let name = self.config.active_profile.clone();
                        self.sync_and_save_profile(&name);
                    }
                    if ui.button("Dismiss").clicked() { self.save_error = None; }
                });
            });
        }
        self.render_preferences_viewport(ctx);
        self.render_about_viewport(ctx);

        let mut dock_state = std::mem::replace(&mut self.dock_state, default_dock_layout());
        {
            let mut viewer = PanelViewer { app: self };
            DockArea::new(&mut dock_state)
                .show_leaf_collapse_buttons(false)
                .style(Style::from_egui(ctx.style().as_ref()))
                .show(ctx, &mut viewer);
        }
        self.dock_state = dock_state;
        if let Some((username, nickname)) = self.block_target.clone() {
            egui::Modal::new(egui::Id::new("block_viewer")).show(ctx, |ui| {
                ui.heading(format!("Block @{username}?"));
                ui.label("This blocks the viewer on TikTok.");
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.block_target = None;
                    } else if crate::theme::action(ui, "block", "Block viewer").clicked() {
                        if let Err(err) = self.moderation.try_enqueue(OutboundAction::Mod {
                            kind: ModActionKind::Ban,
                            target_username: username,
                            target_nickname: Some(nickname),
                            actor: "streamer".to_owned(),
                            reason: None,
                            announce_in_chat: self.config.moderation.announce_streamer_actions,
                        }) {
                            self.push_log("error", format!("Block failed: {err:?}"));
                        }
                        self.block_target = None;
                    }
                });
            });
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}

fn default_dock_layout() -> DockState<DockTab> {
    let mut dock = DockState::new(vec![DockTab::Chat]);
    let surface = dock.main_surface_mut();
    let [_, right] = surface.split_right(
        NodeIndex::root(),
        0.52,
        vec![
            DockTab::SongRequest,
            DockTab::OscVr,
            DockTab::Moderation,
            DockTab::Logs,
        ],
    );
    let _ = surface.split_below(right, 0.56, vec![DockTab::StartLive]);
    dock
}

struct PanelViewer<'a> {
    app: &'a mut TtlAdvanceApp,
}

impl TabViewer for PanelViewer<'_> {
    type Tab = DockTab;

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        tab.title(&self.app.config.language).into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        match tab {
            DockTab::Chat => self.render_chat(ui),
            DockTab::SongRequest => self.render_song_request(ui),
            DockTab::StartLive => {
                egui::ScrollArea::vertical().id_salt("live_controls").show(ui, |ui| {
                    self.render_start_live(ui);
                });
            }
            DockTab::OscVr => self.render_osc_vr(ui),
            DockTab::Moderation => self.render_moderation(ui),
            DockTab::Logs => self.render_logs(ui),
        }
    }
}

impl PanelViewer<'_> {
    fn render_chat(&mut self, ui: &mut Ui) {
        let stats = self.app.tracker.stats_snapshot();
        let lang = self.app.config.language.clone();

        // Clean stats strip only (TTS controls live in Start Live)
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("{} Coins", stats.coins));
            ui.separator();
            ui.strong(format!("{} Viewers", stats.viewers));
            ui.separator();
            ui.strong(format!("{} Likes", stats.likes));
            ui.separator();
            ui.strong(format!("{} Follows", stats.follows));
        });
        ui.separator();

        // Reserve bottom bar height so input stays pinned at the bottom
        let feed_height = (ui.available_height() - 40.0).max(80.0);
        let items: Vec<FeedItem> = self.app.feed.iter().cloned().collect();

        egui::ScrollArea::vertical()
            .id_salt("chat_scroll_feed")
            .max_height(feed_height)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                let full_w = (ui.available_width() - 20.0).max(48.0);
                if items.is_empty() {
                    ui.weak("Waiting for live comments, follows & gifts…");
                }
                for item in items {
                    let stripe_col = self.app.stripe_color(item.stripe);
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_min_width(full_w);
                        ui.horizontal_top(|ui| {
                            // 4px left side color stripe (accent bar only, text stays crisp)
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(4.0, 34.0), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 2.0, stripe_col);

                            ui.vertical(|ui| {
                                ui.set_max_width((full_w - 16.0).max(32.0));
                                ui.horizontal_wrapped(|ui| {
                                    if !item.badge.is_empty() {
                                        ui.strong(&item.badge);
                                    }
                                    ui.strong(&item.nickname);
                                    ui.weak(format!("@{}", item.username));
                                });
                                ui.add(egui::Label::new(&item.body).wrap());
                            });

                        });
                        if item.can_moderate {
                            ui.horizontal_wrapped(|ui| {
                                        if ui.button(tr(&lang, "chat.block")).clicked() {
                                            self.app.block_target = Some((item.username.clone(), item.nickname.clone()));
                                        }
                                        if ui.button(tr(&lang, "chat.mute")).clicked() {
                                            let _ = self.app.moderation.try_enqueue(
                                                OutboundAction::Mod {
                                                    kind: ModActionKind::Mute,
                                                    target_username: item.username.clone(),
                                                    target_nickname: Some(item.nickname.clone()),
                                                    actor: "streamer".to_owned(),
                                                    reason: None,
                                                    announce_in_chat: self
                                                        .app
                                                        .config
                                                        .moderation
                                                        .announce_streamer_actions,
                                                },
                                            );
                                        }
                            });
                        }
                    });
                }
            });

        // Sticky bottom input bar
        ui.separator();
        ui.horizontal(|ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.app.chat_input)
                    .hint_text(tr(&lang, "chat.placeholder"))
                    .desired_width((ui.available_width() - 68.0).max(100.0)),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button(tr(&lang, "chat.send")).clicked() || enter {
                self.app.submit_chat_input();
            }
        });
    }

    fn render_song_request(&mut self, ui: &mut Ui) {
        let music = self.app.spotify.snapshot();

        ui.horizontal(|ui| {
            if ui.available_width() >= 380.0 { ui.strong("Now Playing"); }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let add_clicked = ui.button("+ Add").clicked();
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.app.manual_song_query)
                        .hint_text("Song title or artist…")
                        .desired_width(ui.available_width().clamp(64.0, 170.0)),
                );
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (add_clicked || enter) && !self.app.manual_song_query.trim().is_empty() {
                    let q = self.app.manual_song_query.trim().to_owned();
                    self.app.manual_song_query.clear();
                    self.app.spotify.manual_request("streamer".to_owned(), q);
                }
            });
        });
        ui.add_space(4.0);

        // Fill remaining space so the action buttons stay pinned to the bottom!
        let transport_height = if ui.available_width() < 345.0 { 92.0 } else { 48.0 };
        let selection_height = if self.app.selected_song_id.is_some() { 112.0 } else { 0.0 };
        let list_h = (ui.available_height() - transport_height - selection_height).max(32.0);
        ui.allocate_ui(egui::vec2(ui.available_width(), list_h), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("sr_queue_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let full_w = (ui.available_width() - 20.0).max(48.0);
                    if let Some(np) = &music.now_playing {
                        let is_sel = self.app.selected_song_id.as_deref() == Some(np.id.as_str());
                        let mut frame = egui::Frame::group(ui.style());
                        if is_sel {
                            frame = frame.stroke(egui::Stroke::new(
                                1.5_f32,
                                ui.visuals().hyperlink_color,
                            ));
                        }
                        let resp = frame
                            .show(ui, |ui| {
                                ui.set_min_width(full_w);
                                ui.label(
                                    RichText::new(format!("▶ {}", np.title))
                                        .color(crate::theme::ready(ui))
                                        .strong(),
                                );
                                ui.weak(format!("{} — @{}", np.artist, np.requester));
                            })
                            .response;
                        if resp.interact(egui::Sense::click()).clicked() {
                            self.app.selected_song_id = Some(np.id.clone());
                        }
                    } else {
                        ui.weak("No song playing. Viewers can type !sr <song>.");
                    }

                    ui.add_space(4.0);
                    for (i, s) in music.queue.iter().enumerate() {
                        let is_sel = self.app.selected_song_id.as_deref() == Some(s.id.as_str());
                        let mut frame = egui::Frame::group(ui.style());
                        if is_sel {
                            frame = frame.stroke(egui::Stroke::new(
                                1.5_f32,
                                ui.visuals().hyperlink_color,
                            ));
                        }
                        let resp = frame
                            .show(ui, |ui| {
                                ui.set_min_width(full_w);
                                ui.horizontal(|ui| {
                                    ui.strong(format!("#{}", i + 1));
                                    ui.vertical(|ui| {
                                        ui.strong(&s.title);
                                        ui.weak(format!("{} — @{}", s.artist, s.requester));
                                    });
                                });
                            })
                            .response;
                        if resp.interact(egui::Sense::click()).clicked() {
                            self.app.selected_song_id = Some(s.id.clone());
                        }
                    }
                });
        });

        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let (icon, label) = if music.playing { ("pause", "Pause") } else { ("play", "Play") };
            if crate::theme::action(ui, icon, label).clicked() {
                self.app.spotify.toggle_play_pause();
            }
            if crate::theme::action(ui, "next", "Next track").clicked() {
                self.app.spotify.next_track();
            }
            ui.menu_button("Queue options", |ui| {
                if ui.button("Clear entire queue").clicked() {
                    self.app.selected_song_id = None;
                    self.app.spotify.clear_queue();
                    ui.close_menu();
                }
            });
        });
        let selected = self.app.selected_song_id.as_deref().and_then(|id| {
            music.now_playing.iter().chain(music.queue.iter()).find(|song| song.id == id)
        });
        if let Some(song) = selected {
            ui.label(format!("Selected: {}", song.title));
            ui.horizontal_wrapped(|ui| {
                if music.queue.iter().any(|queued| queued.id == song.id)
                    && ui.button("Remove from queue").clicked() {
                    self.app.spotify.skip_song(song.id.clone());
                    self.app.selected_song_id = None;
                } else if crate::theme::action(ui, "ban", "Block song").clicked() {
                    let banned = &mut self.app.config.spotify.banned_songs;
                    if !banned.iter().any(|title| title.eq_ignore_ascii_case(&song.title)) {
                        banned.push(song.title.clone());
                        if let Err(err) = self.app.config.save(&self.app.config_path) {
                            self.app.push_log("error", format!("Could not save blocked song: {err}"));
                        }
                    }
                    self.app.spotify.ban_song(Some(song.id.clone()), song.title.clone(), song.uri.clone());
                    self.app.selected_song_id = None;
                }
            });
        } else {
            self.app.selected_song_id = None;
        }
    }

    fn render_start_live(&mut self, ui: &mut Ui) {
        let lang = self.app.config.language.clone();
        let ingest_st = self.app.ingest.status();
        let bridge = self.app.bridge.status();
        let obs = self.app.obs.telemetry();
        ui.strong("TikTok");
        let label = match &ingest_st {
            IngestStatus::Connected { handle, .. } => {
                ui.label(format!("@{handle}"));
                "live.stop"
            }
            IngestStatus::Connecting { .. } => "live.cancel",
            _ => "live.start",
        };
        if crate::theme::action(ui, "chat", tr(&lang, label)).clicked() {
            if label == "live.start" {
                self.app.ingest.connect(self.app.config.tiktok_handle.clone());
            } else {
                self.app.ingest.disconnect();
            }
        }
        ui.horizontal_wrapped(|ui| {
            if bridge.connected && bridge.ready {
                ui.colored_label(crate::theme::ready(ui), tr(&lang, "live.automod_running"));
            } else {
                ui.label("Bridge waiting for live tab");
            }
            if crate::theme::action(ui, "open", tr(&lang, "live.open_tab")).clicked() {
                let _ = open::that(self.app.bridge.pairing_url(&self.app.config.tiktok_handle));
            }
        });
        ui.separator();
        if !obs.connected || !obs.streaming {
            self.app.confirm_end = false;
        }
        if !obs.connected {
            ui.label("OBS offline");
            if ui.button("Connect OBS").clicked() {
                self.app.obs.connect(self.app.config.obs.clone());
            }
        } else if obs.streaming {
            ui.strong(format!("OBS live · {}", obs.stream_timecode));
            if self.app.confirm_end {
                ui.label("End the broadcast for everyone?");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Keep streaming").clicked() {
                        self.app.confirm_end = false;
                    } else if ui.button("Confirm end stream").clicked() {
                        self.app.obs.stop_stream();
                        self.app.confirm_end = false;
                    }
                });
            } else if crate::theme::action(ui, "stop", tr(&lang, "live.obs_stop")).clicked() {
                self.app.confirm_end = true;
            }
        } else if crate::theme::action(ui, "live", tr(&lang, "live.obs_start")).clicked() {
            self.app.obs.start_stream();
        }
        if !obs.connected || !obs.mic_known {
            self.app.mic_request = None;
            self.app.mic_error = false;
            ui.weak("Mic unavailable");
        } else {
            if let Some((expected, started)) = self.app.mic_request {
                if obs.mic_muted == expected {
                    self.app.mic_request = None;
                } else if started.elapsed() >= std::time::Duration::from_secs(4) {
                    self.app.mic_request = None;
                    self.app.mic_error = true;
                }
            }
            if self.app.mic_error {
                ui.colored_label(ui.visuals().error_fg_color, "Mic change unconfirmed. Check OBS.");
            }
            if self.app.mic_request.is_some() {
                ui.label("Changing microphone…");
            } else {
                let (icon, label) = if obs.mic_muted { ("muted", "Unmute mic") } else { ("mic", "Mute mic") };
                if crate::theme::action(ui, icon, label).clicked() {
                    self.app.mic_error = false;
                    self.app.mic_request = Some((!obs.mic_muted, std::time::Instant::now()));
                    self.app.obs.toggle_mic_mute(String::new());
                }
            }
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let sr_lbl = if self.app.config.spotify.enabled {
                tr(&lang, "live.sr_on")
            } else {
                tr(&lang, "live.sr_off")
            };
            if ui.button(sr_lbl).clicked()
            {
                self.app.config.spotify.enabled = !self.app.config.spotify.enabled;
                self.app.spotify.update_config(self.app.config.spotify.clone());
                let _ = self.app.event_tx.send(AppEvent::SongRequestsStatus {
                    open: self.app.config.spotify.enabled,
                });
            }

            let tts_lbl = if self.app.config.tts.enabled {
                tr(&lang, "live.tts_on")
            } else {
                tr(&lang, "live.tts_off")
            };
            if ui.button(tts_lbl).clicked()
            {
                self.app.config.tts.enabled = !self.app.config.tts.enabled;
                self.app.tts.update_config(self.app.config.tts.clone());
            }
        });

        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label("Overlay Volume");
            ui.horizontal_wrapped(|ui| {
                let mut vol_changed = false;
                if ui
                    .small_button(if self.app.overlay_muted { "Unmute alerts" } else { "Mute alerts" })
                    .clicked()
                {
                    self.app.overlay_muted = !self.app.overlay_muted;
                    vol_changed = true;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut self.app.config.master_overlay_volume, 0..=100)
                            .suffix("%"),
                    )
                    .changed()
                {
                    vol_changed = true;
                }
                if vol_changed {
                    let effective = if self.app.overlay_muted {
                        0
                    } else {
                        self.app.config.master_overlay_volume
                    };
                    let _ = self
                        .app
                        .event_tx
                        .send(AppEvent::OverlayVolume { volume: effective });
                }
            });

            ui.label("TTS Volume");
            ui.horizontal_wrapped(|ui| {
                if crate::theme::action(ui, "speech", tr(&lang, "live.speech")).clicked() {
                    self.app.tts.panic_abort();
                }
                if ui
                    .add(egui::Slider::new(&mut self.app.config.tts.volume, 0..=100).suffix("%"))
                    .changed()
                {
                    self.app.tts.update_config(self.app.config.tts.clone());
                }
            });
        });
    }

    fn render_osc_vr(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.strong("Universal OSC Router");
            let mut osc_dirty = false;
            ui.horizontal_wrapped(|ui| {
                osc_dirty |= ui.checkbox(&mut self.app.config.osc.enabled, "Enable OSC").changed();
                ui.label("Host:");
                osc_dirty |= ui
                    .add(egui::TextEdit::singleline(&mut self.app.config.osc.host).desired_width(96.0))
                    .changed();
                ui.label("Port:");
                osc_dirty |= ui
                    .add(egui::DragValue::new(&mut self.app.config.osc.port).range(1..=65535))
                    .changed();
                if ui.button("VRChat Preset").clicked() {
                    self.app.config.osc.rules = OscConfig::vrchat_preset_rules();
                    osc_dirty = true;
                }
            });
            let mut remove_idx = None;
            for (idx, rule) in self.app.config.osc.rules.iter_mut().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    osc_dirty |= ui.checkbox(&mut rule.enabled, "").changed();
                    ui.label(&rule.name);
                    ui.weak(&rule.address);
                    if ui.small_button("Test").clicked() {
                        self.app.osc.test_rule(rule.clone());
                    }
                    if ui.small_button("X").clicked() {
                        remove_idx = Some(idx);
                    }
                });
            }
            if let Some(i) = remove_idx {
                self.app.config.osc.rules.remove(i);
                osc_dirty = true;
            }
            if ui.button("+ Add !confetti Rule").clicked() {
                self.app.config.osc.rules.push(OscRule {
                    name: "Chat !confetti".to_owned(),
                    enabled: true,
                    trigger: OscTrigger::ChatCommand {
                        command: "!confetti".to_owned(),
                    },
                    address: "/avatar/parameters/Confetti".to_owned(),
                    value: OscValue::Bool(true),
                    revert_after_ms: Some(2500),
                });
                osc_dirty = true;
            }
            if osc_dirty {
                self.app.osc.update_config(self.app.config.osc.clone());
            }

            ui.separator();
            ui.strong("VR HUD");
            self.app.render_vr_hud_layout(ui);
            ui.horizontal_wrapped(|ui| {
                if self.app.vr_hud_process.is_some() {
                    if ui.add_enabled(!self.app.vr_hud_stop_requested, egui::Button::new("Stop standalone HUD")).clicked() {
                        self.app.stop_vr_hud();
                    }
                } else if ui.button("Launch standalone HUD").clicked()
                    && let Err(err) = self.app.launch_vr_hud()
                {
                    self.app.vr_hud_error = Some(err.to_string());
                }
            });
            if let Some(error) = &self.app.vr_hud_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
                if Path::new("steamvr_hud.log").is_file() && ui.button("Open HUD log").clicked() {
                    let _ = open::that("steamvr_hud.log");
                }
            }
        });
    }

    fn render_moderation(&mut self, ui: &mut Ui) {
        match self.app.moderation.breaker_state() {
            CircuitBreakerState::Closed => {
                ui.label(
                    RichText::new("Outgoing messages allowed")
                        .color(crate::theme::ready(ui)),
                );
            }
            CircuitBreakerState::Open { reason } => {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("Sending paused: {reason}"))
                            .color(ui.visuals().error_fg_color)
                            .strong(),
                    );
                    if ui.button("Resume sending").clicked() {
                        self.app.moderation.reset_circuit_breaker();
                    }
                });
            }
        }
        ui.horizontal(|ui| {
            ui.label("Filter:");
            ui.text_edit_singleline(&mut self.app.mod_log_filter);
        });
        ui.separator();
        let filter = self.app.mod_log_filter.trim().to_ascii_lowercase();
        let records = self.app.moderation.mod_log().snapshot();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for rec in records {
                if !filter.is_empty()
                    && !rec.target_username.to_ascii_lowercase().contains(&filter)
                    && !rec.actor.to_ascii_lowercase().contains(&filter)
                {
                    continue;
                }
                let verb = rec.action.past_tense().to_uppercase();
                let status_str = if rec.succeeded { "OK" } else { "FAILED" };
                ui.label(format!(
                    "[{}] {verb} @{} by @{} ({status_str})",
                    rec.timestamp.format("%H:%M:%S"),
                    rec.target_username,
                    rec.actor
                ));
            }
        });
    }

    fn render_logs(&mut self, ui: &mut Ui) {
        ui.checkbox(&mut self.app.errors_only, "Errors only");
        egui::ScrollArea::vertical()
            .id_salt("sys_logs_scroll")
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if self.app.logs.is_empty() {
                    ui.weak("No system logs yet.");
                }
                for (ts, lvl, msg) in &self.app.logs {
                    if self.app.errors_only && !lvl.eq_ignore_ascii_case("error") { continue; }
                    ui.label(format!("[{}] [{}] {msg}", ts.format("%H:%M:%S"), lvl.to_uppercase()));
                }
            });
    }
}
