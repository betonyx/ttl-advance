# アドオンプロトコル v1 とローカル Event Bus

[English](../en/ADDON_PROTOCOL.md) · [Español (México)](../es-MX/ADDON_PROTOCOL.md) · **日本語** · [简体中文](../zh-CN/ADDON_PROTOCOL.md)

TTL ADVANCE は **`127.0.0.1:17845`**（`ttl_advance.toml` で設定可能）でループバック専用の HTTP + WebSocket サーバーを公開します。オーバーレイ、OSC ルーター、ゲーム連携、単体 SteamVR HUD はすべてこの 1 つのインターフェースに接続します。

---

## 1. WebSocket Event Bus（`ws://127.0.0.1:17845/ws/events`）

接続した各クライアントは、`"event"` でタグ付けされた改行なしの JSON エンベロープを受信します:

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

> **TTS 中断契約:** `/ws/events` を購読するすべての TTS オーバーレイ/アドオンは、`{"event":"tts_abort"}` を受信したら直ちに再生中の音声を中断し（`audio.pause(); audio.src = "";` / `speechSynthesis.cancel()`）、キュー内のメッセージをクリアしなければなりません。

---

## 2. 制御・状態 REST API（`http://127.0.0.1:17845`）

| メソッド | パス | 用途 |
| :--- | :--- | :--- |
| `GET` | `/editor` | ローカル Web オーバーレイスタジオ UI。 |
| `GET` | `/overlay?preset=<name>` | 指定シーンプリセット用の統合 `1080×1920` OBS Browser Source。 |
| `GET` | `/api/status` | UTC 時計、取り込み、ブラウザブリッジ、OBS テレメトリ、Circuit Breaker 状態（VR HUD 準備状況）を返します。 |
| `GET` | `/api/state` | 現在の `goal`、`leaderboard`（Top 3）、`labels`（`latest_follower`、`total_followers`、`latest_gifter`、`top_gifter`）を返します。 |
| `GET` / `POST` | `/api/presets` | `overlay_presets.json` を読み書きし、OBS オーバーレイをライブで再読み込みします。 |
| `GET` | `/api/assets` | `./overlay_assets/` 内の画像/GIF と音声ファイルを一覧表示します。 |
| `POST` | `/api/assets/upload?name=<file>` | 画像/GIF/音声アセット（最大 15 MB）を `./overlay_assets/` にアップロードします。 |
| `GET` | `/assets/{file}` | アップロードされたアセットを安全に配信します。 |
| `POST` | `/api/simulate/{follow\|sub\|gift\|goal}` | シミュレーションテストイベントを Event Bus と OBS にブロードキャストします。 |
| `GET` | `/api/addons` | 検出されたすべての `addons/*/manifest.json` パッケージを一覧表示します。 |
| `POST` | `/api/control/stop-stream` | OBS に配信停止（`StopStream`）を要求します。 |
| `POST` | `/api/control/tts-abort` | 接続中のすべてのオーバーレイ/アドオンに `tts_abort` を即座にブロードキャストします。 |
| `POST` | `/api/music/volume` | Spotify の音量を `+5` または `-5` 刻みで調整します（`{"step":5}`）。 |

---

## 3. アドオンマニフェスト（`addons/<id>/manifest.json`）

TTL ADVANCE は 2 種類の軽量アドオンをサポートします:

1. **静的オーバーレイ / アセットパック（`"kind": "overlay"`）:** HTML/CSS/JS/GIF/WebP のみのバンドル（カスタムアラート、目標、Live Buddies のスプライト/GIF パック）。バックグラウンドプロセスはありません。
2. **プロセスアドオン（`"kind": "process"`）:** 任意の言語（Rust、Python、Node、Go）で書かれた単体実行ファイル/スクリプト。`ws://127.0.0.1:17845/ws/events` に接続し、クラッシュ分離された拡張機能（ユニバーサル OSC、SteamVR HUD、AI TTS）を提供します。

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
