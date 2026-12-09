#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! TTL ADVANCE — Lightweight, modular TikTok Live companion for OBS (MIT).

mod browser_bridge;
mod config;
mod event_bus;
mod i18n;
mod moderation;
mod obs;
mod osc;
mod overlay_presets;
mod protocol;
mod spotify;
mod theme;
mod tiktok_ingest;
mod tracker;
mod tts;
mod ui;

use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use anyhow::Result;
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;
use tracing_subscriber::EnvFilter;

use crate::browser_bridge::start_browser_bridge;
use crate::config::AppConfig;
use crate::event_bus::{EventBusServices, SharedUiPrefs, start_event_bus};
use crate::moderation::{ModLog, spawn_moderation_worker};
use crate::obs::spawn_obs_client;
use crate::osc::spawn_osc_router;
use crate::overlay_presets::PresetStore;
use crate::protocol::AppEvent;
use crate::spotify::spawn_spotify_worker;
use crate::tiktok_ingest::spawn_tiktok_ingest;
use crate::tracker::spawn_tracker;
use crate::tts::spawn_tts_router;
use crate::ui::{AppServices, TtlAdvanceApp};

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config_path = AppConfig::default_path();
    let config = AppConfig::load_or_default(&config_path)?;
    let mod_log = ModLog::load_or_empty(&PathBuf::from("mod_log.json"));
    let presets = PresetStore::load_or_default(&PathBuf::from("overlay_presets.json"));

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    let cancel = CancellationToken::new();
    let (event_tx, _) = broadcast::channel::<AppEvent>(512);
    let ui_prefs = Arc::new(RwLock::new(SharedUiPrefs {
        theme: None,
        language: config.language.clone(),
        chat_colors: config.chat_colors.clone(),
        vr_hud: config.vr_hud.clone(),
        tiktok_handle: config.tiktok_handle.clone(),
    }));

    let (bridge, ingest, obs, moderation, osc, tracker, spotify, tts, event_bus_port) =
        runtime.block_on(async {
            let bridge =
                start_browser_bridge(config.browser_bridge_port, cancel.child_token()).await?;
            let ingest = spawn_tiktok_ingest(event_tx.clone(), cancel.child_token());
            let obs = spawn_obs_client(event_tx.clone(), cancel.child_token());
            let moderation = spawn_moderation_worker(
                bridge.clone(),
                event_tx.clone(),
                mod_log,
                config.moderation.clamped_cooldown_ms(),
                cancel.child_token(),
            );
            let osc = spawn_osc_router(config.osc.clone(), event_tx.clone(), cancel.child_token());
            let tracker = spawn_tracker(
                config.goal.clone(),
                config.leaderboard.clone(),
                event_tx.clone(),
                cancel.child_token(),
            );
            let spotify =
                spawn_spotify_worker(config.spotify.clone(), event_tx.clone(), cancel.child_token());
            let tts = spawn_tts_router(config.tts.clone(), event_tx.clone(), cancel.child_token());
            let event_bus_port = start_event_bus(
                config.event_bus_port,
                EventBusServices {
                    event_tx: event_tx.clone(),
                    ingest: ingest.clone(),
                    bridge: bridge.clone(),
                    obs: obs.clone(),
                    moderation: moderation.clone(),
                    tracker: tracker.clone(),
                    presets: presets.clone(),
                    spotify: spotify.clone(),
                    tts: tts.clone(),
                    ui_prefs: Arc::clone(&ui_prefs),
                },
                cancel.child_token(),
            )
            .await?;

            if config.obs.auto_connect {
                obs.connect(config.obs.clone());
            }

            Ok::<_, anyhow::Error>((
                bridge,
                ingest,
                obs,
                moderation,
                osc,
                tracker,
                spotify,
                tts,
                event_bus_port,
            ))
        })?;

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TTL ADVANCE — TikTok Live Companion")
            .with_inner_size([1120.0, 700.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };

    let app = TtlAdvanceApp::new(
        config,
        config_path,
        AppServices {
            event_tx,
            ingest,
            bridge,
            obs,
            moderation,
            osc,
            tracker,
            spotify,
            tts,
            ui_prefs,
            event_bus_port,
        },
    );

    let ui_res = eframe::run_native(
        "TTL ADVANCE",
        native_options,
        Box::new(move |_cc| {
            Ok(Box::new(app))
        }),
    );

    cancel.cancel();
    runtime.shutdown_timeout(std::time::Duration::from_secs(2));

    if let Err(err) = ui_res {
        anyhow::bail!("eframe exited with error: {err}");
    }
    Ok(())
}
