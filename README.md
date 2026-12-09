# TTL ADVANCE

**English** · [Español (México)](README.es-MX.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

A lightweight, modular, **MIT-licensed** TikTok Live companion for **OBS Studio**, built in **Rust** (`egui` + `egui_dock` + `tokio`).

TTL ADVANCE keeps video encoding and scenes inside OBS (via Restream.io or your official ingest) while giving you an ultra-lightweight (~25–40 MB RAM) dockable desktop workspace for live chat, 1-click moderation, OBS control, and an open local Event Bus for overlays, Universal OSC, and addons.

![TTL ADVANCE main window](docs/screenshots/hero-main-window.png)

---

## Key Features (Phase 1 — Core MVP)

- **Dockable Native UI (`egui` + `egui_dock`):** Drag, split, and rearrange panels with zero embedded browser overhead.
- **Account-Safe Decoupled Architecture:**
  - **Read Plane (Option A):** Strictly read-only `TikTokLive` Python bridge (zero cookies). If your browser tab closes or crashes, all read-only features keep running uninterrupted.
  - **Write Plane (Option B):** One low-RAM `www.tiktok.com/@<handle>/live` tab paired with our MV3 Browser Bridge extension (`extension/`), blocking video streams (`.flv`/`.m3u8`/`.ts`/`.mp4`), gift animations (`.svga`/`.lottie`), and avatars to keep browser RAM minimal while TikTok's own JS handles authentication and signing safely.
- **Moderation & Safety Gates:**
  - Click any chat message → 1-click **Mute (`Silenciar - LIVE completo`)** or **Ban (`Bloquear`)**.
  - Moderator chat commands: `@user !mute [reason]` or `!mute @user [reason]` (and optional `!ban` — **disabled by default**, toggleable in Settings).
  - Optional chat announcements on Mute/Ban (toggleable separately for streamer and moderators).
  - Hard minimum write cooldown (`>= 2000 ms`, default `3500 ms`), priority queue (moderation jumps ahead of chat posts), and an automatic **Circuit Breaker** that pauses outbound writes on consecutive errors or CAPTCHA detection.
  - Local `mod_log.json` audit log of muted/banned users for manual undo reference.
- **OBS Studio Integration (`obs-websocket` v5):** Live FPS/bitrate/timecode telemetry, Start/Stop Stream, and scene switching.
- **Offline Event Simulator:** Test chat, moderator commands, gifts, follows, and goal-reached alerts safely without going live.
- **Local Event Bus & VR-Ready Control API (`127.0.0.1:17845`):** Real-time WebSocket stream (`/ws/events`), status endpoint (`/api/status`), stream stop (`/api/control/stop-stream`), and instant **PANIC MUTE TTS** (`/api/control/tts-abort`).

---

## Quick Start

### Prerequisites
- **Rust** toolchain (`1.85+`, Edition 2024)
- **Python 3.10+** with `TikTokLive`:
  ```powershell
  pip install "TikTokLive>=7.0.0"
  ```
- **Chromium / Brave / Chrome** (only needed if you use outbound chat/moderation via the Low-RAM Browser Bridge)
- **OBS Studio 28+** with `obs-websocket` v5 enabled (`Tools → WebSocket Server Settings`)

### Build & Run
```powershell
git clone https://github.com/betonyx/ttl-advance.git
cd "TTL ADVANCE"
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release
```

### Load the Low-RAM Browser Bridge Extension
1. Open `brave://extensions` (or `chrome://extensions`) and enable **Developer mode**.
2. Click **Load unpacked** and select the `extension/` folder.
3. In **TTL ADVANCE → Settings**, enter your TikTok `@handle`:
   - Click **Start Live** to start read-only chat/gift/viewer ingestion.
   - Click **Open Low-RAM Live Tab (Option B)** to open your live tab, auto-pair the ephemeral token, block the video player, and enable `WRITE BRIDGE: READY`.

---

## Screenshots

| Docked chat | Live controls |
| :---: | :---: |
| ![Chat panel](docs/screenshots/chat-moderation.png) | ![Live controls](docs/screenshots/start-live-panel.png) |

| Overlay Studio | Preferences |
| :---: | :---: |
| ![Overlay Studio editor](docs/screenshots/overlay-studio-editor.png) | ![General preferences](docs/screenshots/preferences-general.png) |

| Celestial (light) theme | OLED (pure black) theme |
| :---: | :---: |
| ![Celestial theme](docs/screenshots/theme-celestial.png) | ![OLED theme](docs/screenshots/theme-oled.png) |

More captures and capture guidelines: [screenshot checklist](docs/SCREENSHOTS.md).

---

## Documentation

All guides are available in **English**, **Spanish (Mexico)**, **Japanese**, and **Simplified Chinese**. Start at the [documentation hub](docs/README.md).

- [User Manual (Themes, Languages, Spotify, TTS, Buddies, SteamVR)](docs/en/USER_MANUAL.md)
- [Architecture & Safety Model](docs/en/ARCHITECTURE.md)
- [Local Overlay Studio & OBS Scene Guide](docs/en/OVERLAY_STUDIO.md)
- [Universal OSC Router Guide](docs/en/OSC_GUIDE.md)
- [Addon Protocol v1 & Event Bus](docs/en/ADDON_PROTOCOL.md)
- [Release & Packaging Guide](docs/en/RELEASE_PACKAGING.md)
- [Contributing Guide](CONTRIBUTING.md)

---

## Roadmap

- [x] **Phase 1 & 1.25:** Core MVP (Dockable `egui` UI, Read-only `TikTokLive` bridge, Low-RAM MV3 Write Bridge, Moderation & Safety Gates, OBS WS v5, Local Event Bus)
- [x] **Phase 1.5:** Core GitHub Documentation
- [x] **Phase 2:** Universal OSC Router (VRChat preset + auto-revert pulses), Local Web Overlay Studio (1 unified `1080×1920` OBS link per preset, AlertBox variations & animations, direct GIF/audio upload, 8-way resize, drag layers, Illustrator snap guides), Multi-Goals (Bar, Circular %, 2D Physics Gift Jar), Labels, Leaderboards (Top 1–10)
- [x] **Phase 2.5:** OSC & Overlay Studio Documentation
- [x] **Phase 3:** OBS-style Desktop UI (`File`/`View`/`Panels`/`Help`, Preferences popup, Profiles Save/Load/Rename, Design Packs `Onyx`/`Celestial`/`OLED` + addon themes, 5 Languages, color-striped Chat, `Start Live` dock), Spotify Premium Song Requests (Active Viewer check + Song Request Banner), Live Buddies (GIF/WebP + Gift Evolution Tiers), OBS-Audio TTS (instant hard-kill panic mute + Edge AI voice addon), Standalone SteamVR (`IVROverlay`) Addon
- [x] **Phase 3.5:** Full Release Documentation & Packaging Guide

---

## License

Licensed under the [MIT License](LICENSE).
