//! Scene-based Overlay Presets (`overlay_presets.json`) and local `./overlay_assets/` scanner.
//! Each preset renders as a single unified 1080x1920 OBS Browser Source URL.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Thread-safe store for overlay scene presets persisted to `overlay_presets.json`.
#[derive(Clone)]
pub struct PresetStore {
    path: PathBuf,
    data: Arc<RwLock<Value>>,
}

/// Discovered local media assets inside `./overlay_assets/`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetInventory {
    pub images: Vec<String>,
    pub audio: Vec<String>,
}

impl PresetStore {
    /// Loads `overlay_presets.json` or initializes a clean default `INICIO` preset.
    #[must_use]
    pub fn load_or_default(path: &Path) -> Self {
        let _ = std::fs::create_dir_all("overlay_assets");
        let loaded = std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .filter(|v| v.get("presets").is_some())
            .unwrap_or_else(default_presets_json);

        let store = Self {
            path: path.to_path_buf(),
            data: Arc::new(RwLock::new(loaded)),
        };
        if !path.exists() {
            let _ = store.save_current();
        }
        store
    }

    /// Returns the full presets JSON document.
    #[must_use]
    pub fn get_all(&self) -> Value {
        self.data
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| default_presets_json())
    }

    /// Replaces and persists the presets JSON document.
    pub fn replace_all(&self, next: Value) -> Result<(), std::io::Error> {
        let mut guard = self.data.write().map_err(|_| std::io::Error::other("Preset store unavailable"))?;
        let pretty = serde_json::to_vec_pretty(&next)?;
        crate::config::atomic_write(&self.path, &pretty)?;
        *guard = next;
        Ok(())
    }

    fn save_current(&self) -> Result<(), std::io::Error> {
        let doc = self.get_all();
        let pretty = serde_json::to_string_pretty(&doc).unwrap_or_else(|_| "{}".to_owned());
        crate::config::atomic_write(&self.path, pretty.as_bytes())
    }
}

/// Scans `./overlay_assets/` for image/GIF and audio files.
#[must_use]
pub fn scan_overlay_assets(dir: &Path) -> AssetInventory {
    let mut images = Vec::new();
    let mut audio = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            match ext.as_str() {
                "gif" | "png" | "jpg" | "jpeg" | "webp" | "svg" => images.push(name.to_owned()),
                "mp3" | "wav" | "ogg" | "m4a" => audio.push(name.to_owned()),
                _ => {}
            }
        }
    }
    images.sort();
    audio.sort();
    AssetInventory { images, audio }
}

fn default_presets_json() -> Value {
    const RAW: &str = r##"{
        "active_preset": "INICIO",
        "master_alert_volume": 100,
        "presets": {
            "INICIO": {
                "width": 1080,
                "height": 1920,
                "show_grid": true,
                "show_safe_zones": true,
                "panels": [
                    {
                        "id": "alertbox",
                        "type": "alertbox",
                        "name": "AlertBox",
                        "enabled": true,
                        "locked": false,
                        "x": 190, "y": 210, "w": 700, "h": 240,
                        "accent": "#25f4ee",
                        "has_bg": true,
                        "opacity": 88,
                        "radius": 24,
                        "font": "Segoe UI",
                        "font_size": 34,
                        "border": true,
                        "align": "center",
                        "custom_css": "",
                        "events": {
                            "follow": {
                                "enabled": true, "tts": false, "media": "", "audio": "", "volume": 80,
                                "layout": "row", "message": "{name} joined the crew!",
                                "duration": 3.5, "anim_s": 0.4, "font": "Segoe UI",
                                "text_color": "#ffffff", "accent": "#25f4ee", "size": 34,
                                "shadow": true, "enter": "fadeInUp", "exit": "fadeOutDown"
                            },
                            "sub": {
                                "enabled": true, "tts": false, "media": "", "audio": "", "volume": 85,
                                "layout": "row", "message": "{name} subscribed!",
                                "duration": 4.5, "anim_s": 0.4, "font": "Segoe UI",
                                "text_color": "#ffffff", "accent": "#a855f7", "size": 36,
                                "shadow": true, "enter": "zoomIn", "exit": "fadeOutDown"
                            },
                            "gift": {
                                "enabled": true, "tts": false, "media": "", "audio": "", "volume": 90,
                                "layout": "row", "message": "{name} sent {count}x {gift} ({coins} coins)!",
                                "duration": 4.5, "anim_s": 0.4, "font": "Segoe UI",
                                "text_color": "#ffffff", "accent": "#fe2c55", "size": 34,
                                "shadow": true, "enter": "bounceIn", "exit": "fadeOutDown"
                            },
                            "goal": {
                                "enabled": true, "tts": false, "media": "", "audio": "", "volume": 100,
                                "layout": "column", "message": "GOAL REACHED: {label} ({target})!",
                                "duration": 5.5, "anim_s": 0.5, "font": "Segoe UI",
                                "text_color": "#ffffff", "accent": "#4ade80", "size": 38,
                                "shadow": true, "enter": "zoomIn", "exit": "fadeOutUp"
                            }
                        }
                    },
                    {
                        "id": "goal",
                        "type": "goal",
                        "name": "Stream Goal",
                        "enabled": true,
                        "locked": false,
                        "x": 90, "y": 1360, "w": 900, "h": 130,
                        "accent": "#25f4ee",
                        "has_bg": true,
                        "opacity": 86,
                        "radius": 24,
                        "font": "Segoe UI",
                        "font_size": 30,
                        "border": false,
                        "align": "left",
                        "goal_style": "bar",
                        "custom_css": ""
                    },
                    {
                        "id": "top3",
                        "type": "top3",
                        "name": "Top 3 Chat",
                        "enabled": true,
                        "locked": false,
                        "x": 640, "y": 500, "w": 390, "h": 270,
                        "accent": "#facc15",
                        "has_bg": true,
                        "opacity": 82,
                        "radius": 20,
                        "font": "Segoe UI",
                        "font_size": 24,
                        "border": false,
                        "align": "left",
                        "custom_css": ""
                    }
                ]
            }
        }
    }"##;
    serde_json::from_str(RAW).unwrap_or(Value::Null)
}
