# TTL ADVANCE

[English](README.md) · **Español (México)** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Un acompañante ligero y modular para **TikTok Live** en **OBS Studio**, con licencia **MIT**, construido en **Rust** (`egui` + `egui_dock` + `tokio`).

TTL ADVANCE mantiene la codificación de video y las escenas dentro de OBS (vía Restream.io o tu ingesta oficial), mientras te ofrece un espacio de trabajo de escritorio acoplable, ultra ligero (~25–40 MB de RAM), para chat en vivo, moderación en 1 clic, control de OBS y un Event Bus local abierto para overlays, OSC universal y addons.

![Ventana principal de TTL ADVANCE](docs/screenshots/hero-main-window.png)

---

## Funciones principales (Fase 1 — MVP base)

- **UI nativa acoplable (`egui` + `egui_dock`):** arrastra, divide y reordena paneles sin la sobrecarga de un navegador embebido.
- **Arquitectura desacoplada y segura para la cuenta:**
  - **Plano de lectura (Opción A):** puente Python `TikTokLive` estrictamente de solo lectura (sin cookies). Si la pestaña del navegador se cierra o falla, todas las funciones de solo lectura siguen funcionando sin interrupción.
  - **Plano de escritura (Opción B):** una sola pestaña de bajo consumo `www.tiktok.com/@<handle>/live` junto con nuestra extensión MV3 para navegador (`extension/`), que bloquea transmisiones de video (`.flv`/`.m3u8`/`.ts`/`.mp4`), animaciones de regalo (`.svga`/`.lottie`) y avatares para mantener mínima la RAM del navegador, mientras el propio JS de TikTok maneja la autenticación y firma de forma segura.
- **Controles de moderación y seguridad:**
  - Haz clic en cualquier mensaje del chat → **Silenciar (`Silenciar - LIVE completo`)** o **Bloquear (`Bloquear`)** en 1 clic.
  - Comandos de chat para moderadores: `@usuario !mute [razón]` o `!mute @usuario [razón]` (y `!ban` opcional, **desactivado por defecto**, se activa en Preferencias).
  - Anuncios opcionales en el chat al silenciar/bloquear (activables por separado para el streamer y para moderadores).
  - Espera mínima de escritura (`>= 2000 ms`, predeterminado `3500 ms`), cola de prioridad (la moderación va delante de los mensajes de chat) y un **Circuit Breaker** automático que pausa las escrituras salientes ante errores consecutivos o detección de CAPTCHA.
  - Registro local `mod_log.json` de usuarios silenciados/bloqueados como referencia para deshacer manualmente.
- **Integración con OBS Studio (`obs-websocket` v5):** telemetría en vivo de FPS/bitrate/timecode, iniciar/detener transmisión y cambio de escenas.
- **Simulador de eventos offline:** prueba chat, comandos de moderador, regalos, follows y alertas de meta alcanzada sin estar en vivo.
- **Event Bus local y API de control lista para VR (`127.0.0.1:17845`):** stream WebSocket en tiempo real (`/ws/events`), endpoint de estado (`/api/status`), detener transmisión (`/api/control/stop-stream`) y **PANIC MUTE TTS** instantáneo (`/api/control/tts-abort`).

---

## Inicio rápido

### Requisitos
- **Toolchain de Rust** (`1.85+`, Edition 2024)
- **Python 3.10+** con `TikTokLive`:
  ```powershell
  pip install "TikTokLive>=7.0.0"
  ```
- **Chromium / Brave / Chrome** (solo si usas el chat/moderación saliente mediante el Low-RAM Browser Bridge)
- **OBS Studio 28+** con `obs-websocket` v5 habilitado (`Tools → WebSocket Server Settings`)

### Compilar y ejecutar
```powershell
git clone https://github.com/betonyx/ttl-advance.git
cd "TTL ADVANCE"
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release
```

### Cargar la extensión Low-RAM Browser Bridge
1. Abre `brave://extensions` (o `chrome://extensions`) y activa el **Modo de desarrollador**.
2. Haz clic en **Cargar descomprimida** y selecciona la carpeta `extension/`.
3. En **TTL ADVANCE → Preferencias**, escribe tu `@handle` de TikTok:
   - Haz clic en **Conectar chat** para iniciar la ingesta de chat/regalos/espectadores de solo lectura.
   - Haz clic en **Abrir Pestaña Live (Opción B)** para abrir tu pestaña en vivo, emparejar automáticamente el token efímero, bloquear el reproductor de video y activar `PUENTE LISTO`.

---

## Capturas

| Chat acoplado | Control de Directo |
| :---: | :---: |
| ![Panel de chat](docs/screenshots/chat-moderation.png) | ![Control de Directo](docs/screenshots/start-live-panel.png) |

| Overlay Studio | Preferencias |
| :---: | :---: |
| ![Editor de Overlay Studio](docs/screenshots/overlay-studio-editor.png) | ![Preferencias generales](docs/screenshots/preferences-general.png) |

| Tema Celestial (claro) | Tema OLED (negro puro) |
| :---: | :---: |
| ![Tema Celestial](docs/screenshots/theme-celestial.png) | ![Tema OLED](docs/screenshots/theme-oled.png) |

Más capturas y reglas de captura: [lista de capturas](docs/SCREENSHOTS.md).

---

## Documentación

Todas las guías están disponibles en **inglés**, **español (México)**, **japonés** y **chino simplificado**. Empieza en el [centro de documentación](docs/es-MX/README.md).

- [Manual de usuario (temas, idiomas, Spotify, TTS, Buddies, SteamVR)](docs/es-MX/USER_MANUAL.md)
- [Arquitectura y modelo de seguridad](docs/es-MX/ARCHITECTURE.md)
- [Overlay Studio local y guía de escena para OBS](docs/es-MX/OVERLAY_STUDIO.md)
- [Guía del router OSC universal](docs/es-MX/OSC_GUIDE.md)
- [Protocolo de addons v1 y Event Bus](docs/es-MX/ADDON_PROTOCOL.md)
- [Guía de compilación y empaquetado](docs/es-MX/RELEASE_PACKAGING.md)
- [Guía de contribución](CONTRIBUTING.md)

---

## Hoja de ruta

- [x] **Fase 1 y 1.25:** MVP base (UI acoplable `egui`, puente `TikTokLive` de solo lectura, Write Bridge MV3 de bajo consumo, controles de moderación y seguridad, OBS WS v5, Event Bus local)
- [x] **Fase 1.5:** Documentación base para GitHub
- [x] **Fase 2:** Router OSC universal (preset de VRChat + pulsos con reversión automática), Overlay Studio web local (1 enlace unificado `1080×1920` por preset, variaciones y animaciones de AlertBox, carga directa de GIF/audio, redimensionado en 8 direcciones, capas arrastrables, guías magnéticas estilo Illustrator), Multi-Metas (barra, % circular, frasco de regalos con física 2D), Labels, Leaderboards (Top 1–10)
- [x] **Fase 2.5:** Documentación de OSC y Overlay Studio
- [x] **Fase 3:** UI de escritorio estilo OBS (`File`/`View`/`Panels`/`Help`, popup de Preferencias, guardar/cargar/renombrar perfiles, paquetes de diseño `Onyx`/`Celestial`/`OLED` + temas de addons, 5 idiomas, chat con franjas de color, dock `Start Live`), peticiones de canciones con Spotify Premium (verificación de espectador activo + banner de peticiones), Live Buddies (GIF/WebP + niveles de evolución por regalos), TTS por audio de OBS (panic mute instantáneo + addon de voz Edge AI), addon independiente de SteamVR (`IVROverlay`)
- [x] **Fase 3.5:** Documentación completa de release y guía de empaquetado

---

## Licencia

Licenciado bajo la [Licencia MIT](LICENSE).
