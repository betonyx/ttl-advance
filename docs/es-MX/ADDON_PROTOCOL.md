# Protocolo de addons v1 y Event Bus local

[English](../en/ADDON_PROTOCOL.md) · **Español (México)** · [日本語](../ja/ADDON_PROTOCOL.md) · [简体中文](../zh-CN/ADDON_PROTOCOL.md)

TTL ADVANCE expone un servidor HTTP + WebSocket solo para loopback en **`127.0.0.1:17845`** (configurable en `ttl_advance.toml`). Los overlays, routers OSC, integraciones de juegos y el SteamVR HUD independiente se conectan a esta única interfaz.

---

## 1. Event Bus por WebSocket (`ws://127.0.0.1:17845/ws/events`)

Cada cliente conectado recibe sobres JSON sin saltos de línea, etiquetados por `"event"`:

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

> **Contrato de aborto de TTS:** cualquier overlay o addon de TTS suscrito a `/ws/events` DEBE abortar de inmediato la reproducción de audio activa (`audio.pause(); audio.src = "";` / `speechSynthesis.cancel()`) y vaciar los mensajes en cola al recibir `{"event":"tts_abort"}`.

---

## 2. API REST de control y estado (`http://127.0.0.1:17845`)

| Método | Ruta | Propósito |
| :--- | :--- | :--- |
| `GET` | `/editor` | UI local de Overlay Studio. |
| `GET` | `/overlay?preset=<name>` | Browser Source unificado `1080×1920` de OBS para el preset de escena indicado. |
| `GET` | `/api/status` | Devuelve reloj UTC, ingesta, puente del navegador, telemetría de OBS y estado del circuit breaker (VR HUD listo). |
| `GET` | `/api/state` | Devuelve `goal`, `leaderboard` (Top 3) y `labels` actuales (`latest_follower`, `total_followers`, `latest_gifter`, `top_gifter`). |
| `GET` / `POST` | `/api/presets` | Lee o guarda `overlay_presets.json` y recarga en vivo los overlays de OBS. |
| `GET` | `/api/assets` | Lista archivos de imagen/GIF y audio en `./overlay_assets/`. |
| `POST` | `/api/assets/upload?name=<file>` | Sube un recurso de imagen/GIF/audio (máx. 15 MB) a `./overlay_assets/`. |
| `GET` | `/assets/{file}` | Sirve de forma segura los recursos subidos. |
| `POST` | `/api/simulate/{follow\|sub\|gift\|goal}` | Emite un evento de prueba simulado al Event Bus y a OBS. |
| `GET` | `/api/addons` | Lista todos los paquetes `addons/*/manifest.json` detectados. |
| `POST` | `/api/control/stop-stream` | Solicita a OBS detener la transmisión (`StopStream`). |
| `POST` | `/api/control/tts-abort` | Emite `tts_abort` de inmediato a todos los overlays/addons conectados. |
| `POST` | `/api/music/volume` | Ajusta el volumen de Spotify en pasos de `+5` o `-5` (`{"step":5}`). |

---

## 3. Manifiesto de addon (`addons/<id>/manifest.json`)

TTL ADVANCE admite dos estilos ligeros de addon:

1. **Overlays estáticos / paquetes de recursos (`"kind": "overlay"`):** bundles puros de HTML/CSS/JS/GIF/WebP (alertas, metas y paquetes de sprites/GIF de Live Buddies personalizados) sin proceso en segundo plano.
2. **Addons de proceso (`"kind": "process"`):** ejecutables o scripts independientes en cualquier lenguaje (Rust, Python, Node, Go) que se conectan a `ws://127.0.0.1:17845/ws/events` para extensiones aisladas ante fallos (OSC universal, SteamVR HUD, TTS con IA).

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
