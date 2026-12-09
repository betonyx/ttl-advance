# Arquitectura y modelo de seguridad

[English](../en/ARCHITECTURE.md) · **Español (México)** · [日本語](../ja/ARCHITECTURE.md) · [简体中文](../zh-CN/ARCHITECTURE.md)

TTL ADVANCE separa **Video**, **Ingesta de lectura** y **Escrituras salientes** en planos estrictamente aislados, de modo que un fallo en uno nunca derribe a los demás y tu cuenta principal de TikTok permanezca protegida.

```
PLANO DE VIDEO (100% oficial)
  OBS Studio ──RTMP──▶ Restream.io / ingest oficial ──▶ TikTok Live

PLANO DE LECTURA (Opción A — sin cookies, sin riesgo para la cuenta)
  TikTok Live ──▶ scripts/tiktok_bridge.py (TikTokLive) ──NDJSON──▶ src/tiktok_ingest.rs
                                                                            │
PLANO DE ESCRITURA (Opción B — pestaña autenticada de bajo consumo)         ▼
  www.tiktok.com/@user/live (extensión MV3, video bloqueado) ◀──ws── src/browser_bridge.rs
                                                                            ▲
NÚCLEO DE EJECUCIÓN (Rust + Tokio + egui_dock)                              │
  ├── src/moderation.rs  (cola de prioridad, espera >=2 s, Circuit Breaker, mod_log.json)
  ├── src/obs.rs         (obs-websocket v5: telemetría a 1 Hz, iniciar/detener, escenas)
  ├── src/event_bus.rs   (127.0.0.1:17845 — /ws/events, /api/status, /api/control/*)
  └── src/ui.rs          (UI nativa acoplable + simulador offline)
```

---

## 1. Plano de lectura (`src/tiktok_ingest.rs` + `scripts/tiktok_bridge.py`)

- Estrictamente **de solo lectura**: nunca lee ni adjunta cookies `sessionid` de TikTok.
- Se ejecuta como proceso hijo supervisado (`kill_on_drop(true)`) que se comunica por NDJSON UTF-8 en `stdout`.
- Deduplica eventos con un búfer circular de 600 elementos de `msg_id` y aplica retroceso exponencial (`30s..120s`) si TikTok devuelve `DEVICE_BLOCKED`.
- Si la pestaña del navegador (plano de escritura) se cierra o falla, el plano de lectura, la telemetría de OBS, los overlays y los futuros addons de OSC/juegos siguen funcionando sin interrupción.

---

## 2. Plano de escritura (`src/browser_bridge.rs` + `extension/`)

- Se enlaza estrictamente a `127.0.0.1:17846/bridge`.
- Autentica las conexiones con un token efímero hexadecimal de 256 bits comparado en tiempo constante; solo se permite **1 cliente activo**.
- **Autoemparejamiento:** al hacer clic en **Abrir Pestaña Live** se abre `https://www.tiktok.com/@<handle>/live#ttl_port=...&ttl_token=...`. `extension/content.js` lee el hash, lo elimina inmediatamente de la barra de direcciones con `history.replaceState` y se empareja con el servidor local.
- **Bloqueo de bajo consumo (`extension/rules.json`):** las reglas MV3 `declarativeNetRequest` bloquean transmisiones `.flv`/`.m3u8`/`.ts`/`.mp4`, URLs de ingesta `pull-flv`/`pull-hls`/`pull-cmaf`, animaciones de regalo `.svga`/`.lottie` y avatares (`avt`), reduciendo drásticamente la RAM del navegador sin romper los scripts oficiales de chat y moderación de TikTok.
- **Selectores DOM verificados (`extension/content.js`):**
  - Fila de chat: `[data-e2e="chat-message"]`
  - Handle del propietario: `[data-e2e="message-owner-name"]`
  - Disparador del menú de acciones: `[data-e2e="more-action-button"]`
  - Elementos del popover flotante: `[data-floating-ui-portal] [role="dialog"] .tux-menu-item` que coincidan con `Silenciar`/`Mute` (silenciar todo el LIVE) y `Bloquear`/`Block` (ban).
- **Circuit Breaker de reconexión (`extension/background.js`):** deja de reconectar después de 6 intentos fallidos para que las sesiones con la app cerrada nunca saturen localhost.

---

## 3. Moderación y seguridad de la cuenta principal (`src/moderation.rs`)

- **Cola de prioridad:** las acciones de `Mute` y `Ban` siempre van delante de los anuncios opcionales de `SendChat`.
- **Espera mínima de escritura:** impone un intervalo mínimo de `>= 2000 ms` (predeterminado `3500 ms`) entre dos escrituras salientes a TikTok.
- **Circuit Breaker:** se abre automáticamente tras 3 fallos consecutivos o de inmediato si la extensión detecta un CAPTCHA (`safety_blocked: true`). Requiere restablecimiento manual en el panel **Silenciados / Bloqueados**.
- **Permisos de moderadores (Opción B):**
  - Los moderadores de confianza (insignia de mod de TikTok o lista permitida configurada) pueden ejecutar `@usuario !mute [razón]` o `!mute @usuario [razón]`.
  - `@usuario !ban [razón]` está **desactivado por defecto** y debe habilitarse explícitamente en Preferencias.
- **Registro de auditoría:** cada intento de silencio o bloqueo se guarda en `mod_log.json` como referencia para deshacerlo manualmente.

---

## 4. Estrategia híbrida de audio y overlays

- Todos los overlays visuales (Fase 2+) y el audio TTS (Fase 3) se ejecutan dentro de **Browser Sources de OBS** alimentados por `ws://127.0.0.1:17845/ws/events`; no se necesitan cables de audio virtuales y tienes control total desde el mezclador de OBS.
- Al hacer clic en **PANIC MUTE TTS** (o `POST /api/control/tts-abort`) se emite inmediatamente `{"event":"tts_abort"}` para que el Browser Source de TTS aborte la reproducción activa a mitad de palabra (`<10 ms`).
