# Lista de capturas para GitHub

[English](../SCREENSHOTS.md) · **Español (México)** · [日本語](../ja/SCREENSHOTS.md) · [简体中文](../zh-CN/SCREENSHOTS.md)

Usa esta lista para capturar las imágenes que hacen útil la portada de GitHub y las notas de la release. Guarda los archivos finales en `docs/screenshots/`.

## 0. Capturas ya incluidas

Estos archivos ya están en `docs/screenshots/` y enlazados en los README y manuales:

`hero-main-window.png`, `chat-moderation.png`, `start-live-panel.png`, `overlay-studio-editor.png`, `preferences-general.png`, `preferences-design-packs.png`, `preferences-spotify.png`, `preferences-moderation.png`, `preferences-vr-hud.png`, `theme-celestial.png`, `theme-oled.png`.

## 1. Reglas de captura

- **Formato:** PNG, sRGB, sin transparencia para capturas de UI.
- **App de escritorio:** captura a `1920x1080` (o `2560x1440`) con escalado de Windows al `100%`.
- **Overlay Studio:** captura el navegador a `1600x1000` o más para que el lienzo 9:16 se lea bien.
- **Privacidad:** oculta o reemplaza `@handles`, nombres de espectadores, avatares, tokens, contraseñas de OBS y secretos de Spotify. Usa el **Simulador** integrado y nombres de demostración.
- **Consistencia:** usa el paquete **Onyx** para el set principal y agrega una variante `Celestial` y otra `OLED` si hay espacio.
- **Peso:** cada archivo debe pesar menos de `2 MB`; optimiza con `pngquant` u `oxipng`.
- **Nombres:** `nombre-funcion.png` y, para UI traducida, `nombre-funcion.es-MX.png`, `.ja.png`, `.zh-CN.png`.

## 2. Capturas obligatorias

| # | Archivo | Qué mostrar | Dónde se usa |
| :---: | :--- | :--- | :--- |
| 1 | `hero-main-window.png` | App completa con `Chat` + `Peticiones de Música` + `Control de Directo` + `OSC y VR`, barra de estado de OBS en vivo. | Portada del README |
| 2 | `chat-moderation.png` | Chat de cerca con franjas laterales de 4 px, insignias `[MOD]`/`[ME]`, botones Silenciar/Bloquear y campo fijo. | Cuadrícula de funciones |
| 3 | `start-live-panel.png` | Panel `Control de Directo` con `Puente listo`, TTS, volumen y estado de peticiones. | Cuadrícula de funciones |
| 4 | `preferences-general.png` | `Archivo → Preferencias → General y perfiles` con handle, idioma y perfiles. | Manual |
| 5 | `preferences-design-packs.png` | Paquetes de diseño y editor de colores laterales del chat. | Manual |
| 6 | `preferences-spotify.png` | Campos de Spotify OAuth, reglas de peticiones y canciones bloqueadas. | Manual |
| 7 | `preferences-moderation.png` | Mods de confianza, espera de escritura y anuncios. | Manual |
| 8 | `preferences-vr-hud.png` | Tamaño de texto, filas, opacidad, tamaño físico y acoplamiento del VR HUD. | Manual |
| 9 | `overlay-studio-editor.png` | Overlay Studio de 3 columnas con lienzo 9:16, capas e inspector. | README / Guía de overlays |
| 10 | `overlay-alertbox.png` | Inspector de AlertBox con eventos, carga de medios, animaciones y variaciones. | Guía de overlays |
| 11 | `overlay-goals.png` | Metas de barra, % circular y frasco de regalos con física 2D. | Guía de overlays |
| 12 | `overlay-leaderboards-buddies.png` | Leaderboard Top 1–10 y Live Buddies con niveles de evolución. | Guía de overlays |
| 13 | `obs-scene.png` | Escena de OBS con un Browser Source `1080x1920` apuntando a `/overlay?preset=...`. | Inicio rápido |
| 14 | `osc-router.png` | Panel OSC con preset de VRChat cargado y una regla activa. | Guía de OSC |
| 15 | `steamvr-hud.png` | SteamVR HUD en VR: chat, reloj, estado de OBS y controles de música. | README / Manual |
| 16 | `steamvr-hud-placement.png` | Menú de colocación: muñeca, mano, torso, visor, mundo, opacidad y Grab panel. | Manual |
| 17 | `extension-popup.png` | Popup de la extensión con versión y `Connected · Live tab ready`. | Guía de arquitectura |
| 18 | `event-bus-status.png` | JSON de `http://127.0.0.1:17845/api/status` en el navegador (oculta tokens). | Guía de addons |
| 19 | `release-assets.png` | Página de GitHub Release con el ZIP portátil, archivos fuente y checksum. | Guía de release |
| 20 | `architecture-diagram.png` | Diagrama limpio de los planos de video/lectura/escritura (`1600x900`). | Guía de arquitectura |

## 3. Capturas opcionales

| Archivo | Qué mostrar |
| :--- | :--- |
| `theme-celestial.png` | Ventana principal con el paquete claro `Celestial`. |
| `theme-oled.png` | Ventana principal con el paquete `OLED`. |
| `offline-simulator.png` | Pestaña Simulador disparando chat, regalo, follow y meta. |
| `song-queue.png` | Cola de canciones con Now Playing, Skip, Ban y volumen. |
| `tts-settings.png` | Preferencias `TTS y modelos de voz` con el addon Edge AI. |
| `mod-log.png` | Panel `Silenciados / Bloqueados` con el registro de auditoría local. |

## 4. Vista previa social de GitHub

Crea una imagen de **`1280x640`** llamada `social-preview.png`:

- Izquierda: el logotipo de TTL ADVANCE.
- Derecha: un recorte de `hero-main-window.png`.
- Línea inferior: `MIT · Rust · OBS-ready · Low RAM`.
- Súbela en **Repository → Settings → General → Social preview**.

## 5. Variantes traducidas

Para cada README de idioma, captura al menos la portada y el chat después de cambiar el idioma de la UI:

| Idioma | Archivos |
| :--- | :--- |
| Español (MX) | `hero-main-window.es-MX.png`, `chat-moderation.es-MX.png` |
| 日本語 | `hero-main-window.ja.png`, `chat-moderation.ja.png` |
| 简体中文 | `hero-main-window.zh-CN.png`, `chat-moderation.zh-CN.png` |

## 6. Verificación final de enlaces

Antes de publicar, confirma que no queden datos personales, tokens ni nombres reales de espectadores en ninguna captura.
