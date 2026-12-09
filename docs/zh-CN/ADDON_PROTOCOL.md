# 插件协议 v1 与本地 Event Bus

[English](../en/ADDON_PROTOCOL.md) · [Español (México)](../es-MX/ADDON_PROTOCOL.md) · [日本語](../ja/ADDON_PROTOCOL.md) · **简体中文**

TTL ADVANCE 在 **`127.0.0.1:17845`**（可在 `ttl_advance.toml` 中配置）公开一个仅限环回的 HTTP + WebSocket 服务器。Overlay、OSC 路由器、游戏集成和独立 SteamVR HUD 都连接到这一个接口。

---

## 1. WebSocket Event Bus（`ws://127.0.0.1:17845/ws/events`）

每个连接的客户端都会收到按 `"event"` 标记的无换行 JSON 信封：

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

### `follow`、`subscribe`、`like`、`join`、`viewer_count`
```json
{ "event": "follow", "data": { "user_id": "123", "username": "alice", "nickname": "Alice", "simulated": false } }
{ "event": "subscribe", "data": { "user_id": "123", "username": "alice", "nickname": "Alice", "simulated": false } }
{ "event": "like", "data": { "user_id": "123", "username": "alice", "count": 15, "total": 1200, "simulated": false } }
{ "event": "join", "data": { "user_id": "123", "username": "alice", "nickname": "Alice" } }
{ "event": "viewer_count", "data": { "count": 42 } }
```

### `goal_update`、`goal_reached`、`leaderboard_update`、`overlay_presets_updated`、`tts_abort`
```json
{ "event": "goal_update", "data": { "id": "main_goal", "label": "Stream Goal", "kind": "coins", "style": "jar", "current": 250, "target": 500, "recent_contributor": "alice" } }
{ "event": "goal_reached", "data": { "goal_id": "main_goal", "label": "Stream Goal", "target": 500, "simulated": true } }
{ "event": "leaderboard_update", "data": { "mode": "combined", "entries": [{ "username": "alice", "nickname": "Alice", "score": 120, "coins": 10, "active_minutes": 4, "messages": 5 }] } }
{ "event": "overlay_presets_updated" }
{ "event": "tts_abort" }
```

> **TTS 中止约定：** 任何订阅 `/ws/events` 的 TTS Overlay 或插件在收到 `{"event":"tts_abort"}` 后必须立即中止当前音频播放（`audio.pause(); audio.src = "";` / `speechSynthesis.cancel()`）并清空排队消息。

---

## 2. 控制与状态 REST API（`http://127.0.0.1:17845`）

| 方法 | 路径 | 用途 |
| :--- | :--- | :--- |
| `GET` | `/editor` | 本地 Web Overlay Studio UI。 |
| `GET` | `/overlay?preset=<name>` | 指定场景预设的统一 `1080×1920` OBS 浏览器源。 |
| `GET` | `/api/status` | 返回 UTC 时钟、采集、浏览器桥接、OBS 遥测和 Circuit Breaker 状态（VR HUD 就绪）。 |
| `GET` | `/api/state` | 返回当前 `goal`、`leaderboard`（Top 3）和 `labels`（`latest_follower`、`total_followers`、`latest_gifter`、`top_gifter`）。 |
| `GET` / `POST` | `/api/presets` | 读取或保存 `overlay_presets.json`，并实时热重载 OBS Overlay。 |
| `GET` | `/api/assets` | 列出 `./overlay_assets/` 中的图片/GIF 和音频文件。 |
| `POST` | `/api/assets/upload?name=<file>` | 将图片/GIF/音频资源（最大 15 MB）上传到 `./overlay_assets/`。 |
| `GET` | `/assets/{file}` | 安全提供已上传资源。 |
| `POST` | `/api/simulate/{follow\|sub\|gift\|goal}` | 向 Event Bus 和 OBS 广播模拟测试事件。 |
| `GET` | `/api/addons` | 列出所有已发现的 `addons/*/manifest.json` 包。 |
| `POST` | `/api/control/stop-stream` | 请求 OBS 停止直播（`StopStream`）。 |
| `POST` | `/api/control/tts-abort` | 立即向所有已连接 Overlay/插件广播 `tts_abort`。 |
| `POST` | `/api/music/volume` | 以 `+5` 或 `-5` 为步进调整 Spotify 音量（`{"step":5}`）。 |

---

## 3. 插件清单（`addons/<id>/manifest.json`）

TTL ADVANCE 支持两种轻量插件样式：

1. **静态 Overlay / 资源包（`"kind": "overlay"`）：** 纯 HTML/CSS/JS/GIF/WebP 包（自定义警报、目标、Live Buddies 精灵/GIF 包），没有后台进程。
2. **进程插件（`"kind": "process"`）：** 任意语言（Rust、Python、Node、Go）的独立可执行文件/脚本，连接 `ws://127.0.0.1:17845/ws/events`，实现崩溃隔离的扩展（通用 OSC、SteamVR HUD、AI TTS）。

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
