# Addon Protocol v1 & Local Event Bus

TTL ADVANCE exposes a loopback-only HTTP + WebSocket server on **`127.0.0.1:17845`** (configurable in `ttl_advance.toml`). Overlays, OSC routers, game integrations, and the future standalone SteamVR HUD all connect to this single interface.

---

## 1. WebSocket Event Bus (`ws://127.0.0.1:17845/ws/events`)

Every connected client receives newline-free JSON envelopes tagged by `"event"`:

### `chat`
```json
{
  "event": "chat",
  "data": {
    "id": "741234567890",
    "user_id": "681234567890",
    "username": "viewer_handle",
    "nickname": "Viewer Name",
    "text": "hello!",
    "is_moderator": false,
    "timestamp": "2026-12-09T03:30:00Z",
    "simulated": false
  }
}
```

### `gift`
```json
{
  "event": "gift",
  "data": {
    "user_id": "681234567890",
    "username": "viewer_handle",
    "nickname": "Viewer Name",
    "gift_name": "Galaxy",
    "coins": 1000,
    "repeat_count": 1,
    "timestamp": "2026-12-09T03:30:05Z",
    "simulated": false
  }
}
```

### `follow`, `subscribe`, `like`, `join`, `viewer_count`
```json
{ "event": "follow", "data": { "user_id": "123", "username": "alice", "nickname": "Alice", "simulated": false } }
{ "event": "subscribe", "data": { "user_id": "123", "username": "alice", "nickname": "Alice", "simulated": false } }
{ "event": "like", "data": { "user_id": "123", "username": "alice", "count": 15, "total": 1200, "simulated": false } }
{ "event": "join", "data": { "user_id": "123", "username": "alice", "nickname": "Alice" } }
{ "event": "viewer_count", "data": { "count": 42 } }
```

### `goal_update`, `goal_reached`, `leaderboard_update`, `overlay_presets_updated`, `tts_abort`
```json
{ "event": "goal_update", "data": { "id": "main_goal", "label": "Stream Goal", "kind": "coins", "style": "jar", "current": 250, "target": 500, "recent_contributor": "alice" } }
{ "event": "goal_reached", "data": { "goal_id": "main_goal", "label": "Stream Goal", "target": 500, "simulated": true } }
{ "event": "leaderboard_update", "data": { "mode": "combined", "entries": [{ "username": "alice", "nickname": "Alice", "score": 120, "coins": 10, "active_minutes": 4, "messages": 5 }] } }
{ "event": "overlay_presets_updated" }
{ "event": "tts_abort" }
```

> **TTS Abort Contract:** Any TTS overlay or addon subscribed to `/ws/events` MUST immediately abort active audio playback (`audio.pause(); audio.src = "";` / `speechSynthesis.cancel()`) and clear queued messages upon receiving `{"event":"tts_abort"}`.

---

## 2. Control & Status REST API (`http://127.0.0.1:17845`)

| Method | Path | Purpose |
| :--- | :--- | :--- |
| `GET` | `/editor` | Local Web Overlay Studio UI. |
| `GET` | `/overlay?preset=<name>` | Unified `1080×1920` OBS Browser Source for the given scene preset. |
| `GET` | `/api/status` | Returns UTC clock, ingest, browser bridge, OBS telemetry, and circuit breaker state (VR HUD ready). |
| `GET` | `/api/state` | Returns current `goal`, `leaderboard` (Top 3), and `labels` (`latest_follower`, `total_followers`, `latest_gifter`, `top_gifter`). |
| `GET` / `POST` | `/api/presets` | Reads or saves `overlay_presets.json` and hot-reloads OBS overlays live. |
| `GET` | `/api/assets` | Lists image/GIF and audio files in `./overlay_assets/`. |
| `POST` | `/api/assets/upload?name=<file>` | Uploads an image/GIF/audio asset (max 15 MB) into `./overlay_assets/`. |
| `GET` | `/assets/{file}` | Serves uploaded overlay assets safely. |
| `POST` | `/api/simulate/{follow\|sub\|gift\|goal}` | Broadcasts a simulated test event to the Event Bus & OBS. |
| `GET` | `/api/addons` | Lists all discovered `addons/*/manifest.json` packages. |
| `POST` | `/api/control/stop-stream` | Requests OBS to stop streaming (`StopStream`). |
| `POST` | `/api/control/tts-abort` | Broadcasts `tts_abort` immediately to all connected overlays/addons. |

---

## 3. Addon Manifest (`addons/<id>/manifest.json`)

TTL ADVANCE supports two lightweight addon styles:
1. **Static Overlays / Asset Packs (`"kind": "overlay"`):** Pure HTML/CSS/JS/GIF/WebP bundles (custom Alerts, Goals, Live Buddies sprite/GIF packs) with no background process.
2. **Process Addons (`"kind": "process"`):** Standalone executables/scripts in any language (Rust, Python, Node, Go) that connect to `ws://127.0.0.1:17845/ws/events` for crash-isolated extensions (Universal OSC, SteamVR HUD, AI TTS).

```json
{
  "id": "example-addon",
  "name": "Example Overlay",
  "version": "0.1.0",
  "kind": "overlay",
  "permissions": ["events:read"],
  "entry": "index.html"
}
```
