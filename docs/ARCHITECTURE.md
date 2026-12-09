# Architecture & Safety Model

TTL ADVANCE separates **Video**, **Read Ingestion**, and **Outbound Writes** into strictly isolated planes so a failure in one never takes down the others—and so your main TikTok account stays protected.

```
VIDEO PLANE (100% Official)
  OBS Studio ──RTMP──▶ Restream.io / Official Ingest ──▶ TikTok Live

READ PLANE (Option A — Zero Cookies, Zero Account Risk)
  TikTok Live ──▶ scripts/tiktok_bridge.py (TikTokLive) ──NDJSON──▶ src/tiktok_ingest.rs
                                                                           │
WRITE PLANE (Option B — Low-RAM Authenticated Tab)                         ▼
  www.tiktok.com/@user/live (MV3 extension, video blocked) ◀──ws── src/browser_bridge.rs
                                                                           ▲
CORE RUNTIME (Rust + Tokio + egui_dock)                                    │
  ├── src/moderation.rs  (Priority queue, >=2s cooldown, Circuit Breaker, mod_log.json)
  ├── src/obs.rs         (obs-websocket v5: 1 Hz telemetry, Start/Stop, scenes)
  ├── src/event_bus.rs   (127.0.0.1:17845 — /ws/events, /api/status, /api/control/*)
  └── src/ui.rs          (Native dockable egui UI + Offline Simulator)
```

---

## 1. Read Plane (`src/tiktok_ingest.rs` + `scripts/tiktok_bridge.py`)

- Strictly **read-only**: never reads or attaches TikTok `sessionid` cookies.
- Runs as a supervised child process (`kill_on_drop(true)`) communicating over UTF-8 NDJSON on `stdout`.
- Deduplicates events using a 600-item `msg_id` ring buffer and applies exponential backoff (`30s..120s`) if TikTok returns `DEVICE_BLOCKED`.
- If the browser tab (Write Plane) is closed or crashes, the Read Plane, OBS telemetry, overlays, and future OSC/game addons continue running uninterrupted.

---

## 2. Write Plane (`src/browser_bridge.rs` + `extension/`)

- Binds strictly to `127.0.0.1:17846/bridge`.
- Authenticates upgrades using an ephemeral 256-bit hex token compared in constant time; at most **1 active client** is allowed.
- **Auto-pairing:** Clicking **Open Low-RAM Live Tab (Option B)** opens `https://www.tiktok.com/@<handle>/live#ttl_port=...&ttl_token=...`. `extension/content.js` reads the hash, immediately strips it from the address bar via `history.replaceState`, and pairs with the local server.
- **Low-RAM Blocking (`extension/rules.json`):** MV3 `declarativeNetRequest` rules block `.flv`/`.m3u8`/`.ts`/`.mp4` streams, `pull-flv`/`pull-hls`/`pull-cmaf` ingest URLs, `.svga`/`.lottie` gift animations, and avatar images (`avt`), drastically reducing browser RAM while keeping TikTok's official chat/moderation scripts intact.
- **Verified DOM Selectors (`extension/content.js`):**
  - Chat row: `[data-e2e="chat-message"]`
  - Owner handle: `[data-e2e="message-owner-name"]`
  - Action menu trigger: `[data-e2e="more-action-button"]`
  - Floating popover items: `[data-floating-ui-portal] [role="dialog"] .tux-menu-item` matching `Silenciar`/`Mute` (Mute for entire LIVE) and `Bloquear`/`Block` (Ban).
- **Reconnect Circuit Breaker (`extension/background.js`):** Stops reconnecting after 6 failed attempts so closed-app sessions never spam localhost.

---

## 3. Moderation & Main-Account Safety (`src/moderation.rs`)

- **Priority Queue:** `Mute` and `Ban` actions always jump ahead of optional `SendChat` announcements.
- **Hard Write Cooldown:** Enforces a minimum interval of `>= 2000 ms` (default `3500 ms`) between any two outbound TikTok writes.
- **Circuit Breaker:** Trips `Open` automatically after 3 consecutive failures or immediately if the extension detects a CAPTCHA (`safety_blocked: true`). Requires manual reset in the **Muted / Banned** panel.
- **Moderator Permissions (Option B):**
  - Trusted moderators (TikTok mod badge or configured allowlist) can run `@user !mute [reason]` or `!mute @user [reason]`.
  - `@user !ban [reason]` is **disabled by default** and must be explicitly enabled in Settings.
- **Audit Log:** Every mute/ban attempt is persisted to `mod_log.json` for easy manual undo reference.

---

## 4. Hybrid Audio & Overlay Strategy

- All visual overlays (Phase 2+) and TTS audio (Phase 3) run inside **OBS Browser Sources** fed by `ws://127.0.0.1:17845/ws/events`—no virtual audio cables required, full OBS Mixer control.
- Clicking **PANIC MUTE TTS** (or `POST /api/control/tts-abort`) immediately broadcasts `{"event":"tts_abort"}` so the TTS Browser Source aborts active playback mid-word (`<10 ms`).
