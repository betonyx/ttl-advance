# TTL ADVANCE — Manual de usuario

[English](../en/USER_MANUAL.md) · **Español (México)** · [日本語](../ja/USER_MANUAL.md) · [简体中文](../zh-CN/USER_MANUAL.md)

![Ventana principal de TTL ADVANCE](../screenshots/hero-main-window.png)

## 1. Ventana principal y barra de menús

TTL ADVANCE usa un diseño de escritorio acoplable, estilo **OBS Studio** (~25–40 MB de RAM):

- **`Archivo`**
  - **Preferencias…** — Abre el modal de configuración de 2 columnas (`General y perfiles`, `Paquetes de diseño e idioma`, `Colores laterales del chat`, `OBS Studio`, `Spotify Premium`, `Moderación`, `Addons`, además de pestañas por addon).
  - **Abrir Overlay Studio** — Abre `http://127.0.0.1:17845/editor` en tu navegador (ciérralo durante el directo para usar 0 MB de RAM extra).
  - **Guardar perfil / Cargar perfil / Guardar perfil como…** — Administra perfiles de configuración con nombre en `./profiles/<nombre>.toml`.
- **`Vista`** — Muestra u oculta la **barra de estado de OBS** inferior (`LIVE/OFFLINE | Kbps | FPS | Escena`) o **Restablecer diseño**.
- **`Paneles`** — Muestra u oculta cualquier panel acoplable (`Chat`, `Peticiones de Música`, `Control de Directo`, `OSC y VR`, `Moderación`, `Registros`).
- **`Ayuda`** — Enlaces a GitHub, Ko-fi y Acerca de.

---

## 2. Paquetes de diseño e idiomas (`Archivo → Preferencias → Paquetes de diseño e idioma`)

![Paquetes de diseño e idioma](../screenshots/preferences-design-packs.png)

- **Paquetes de diseño integrados:**
  - **Onyx (predeterminado):** interfaz oscura elegante (`#14151c` / `#fe2c55`).
  - **Celestial (blanco):** interfaz clara de alta legibilidad.
  - **OLED (negro puro):** fondo `#000000` real para monitores OLED.
- **Paquetes de diseño de addons:** coloca un `theme.toml` dentro de `addons/<tu-paquete>/theme.toml` y haz clic en **Recargar temas de addons**:
  ```toml
  id = "cyber-mint"
  name = "Cyber Mint"
  dark = true
  bg = [12, 16, 20]
  panel = [18, 24, 30]
  widget = [26, 34, 44]
  border = [44, 58, 72]
  text = [235, 248, 245]
  accent = [37, 244, 238]
  ```
- **Idiomas compatibles:** `English (US)`, `Español (México)`, `日本語`, `简体中文`, `繁體中文`.

---

## 3. Chat, moderación y panel `Control de Directo`

| Chat | Control de Directo |
| :---: | :---: |
| ![Chat y moderación](../screenshots/chat-moderation.png) | ![Controles y audio](../screenshots/start-live-panel.png) |

- **Panel de chat:**
  - La barra superior muestra en vivo **Monedas · Espectadores · Me gusta · Seguidores**, **TTS: ON/OFF** y **Saltar / Silenciar TTS**.
  - Cada fila tiene una **franja lateral izquierda de 4 px** personalizable (en `Preferencias → Colores laterales del chat`) para No seguidores, Seguidores, `[MOD]`, `[ME]` Streamer, Fanclub/Subs, Regalos y Follows; así el texto se mantiene limpio y legible.
  - Los comentarios incluyen botones en línea **Silenciar** (`Silenciar - LIVE completo`) y **Bloquear** (`Bloquear`).
  - El campo **Escribe un mensaje** permanece fijo al desplazarte y acepta los comandos locales `@usuario !mute [razón]` / `@usuario !ban [razón]`.
- **Panel `Control de Directo`:**
  - **Conectar chat / Desconectar chat** — Inicia o detiene la ingesta de solo lectura de TikTok (`Opción A`).
  - **Abrir Pestaña Live** — Abre `www.tiktok.com/@<handle>/live` con la extensión MV3 de bajo consumo autoemparejada; se pone en verde **`Puente listo`** cuando está lista (`Opción B`).
  - **Peticiones activas / Peticiones cerradas** — Abre o cierra las solicitudes `!sr` y actualiza automáticamente el **Banner de Peticiones** en OBS.
  - **TTS: ON/OFF** — Activa o desactiva el TTS por audio de OBS.
  - **Volumen de overlay y Volumen de TTS** — Deslizadores rápidos con botones de silencio instantáneo.

![Ajustes de moderación y seguridad de la cuenta](../screenshots/preferences-moderation.png)

---

## 4. Peticiones de música con Spotify Premium (verificación de espectador activo)

![Spotify Premium y reglas de peticiones](../screenshots/preferences-spotify.png)

1. Crea una app en el Spotify Developer Dashboard y configura la Redirect URI como:
   ```text
   http://127.0.0.1:17845/api/spotify/callback
   ```
2. En **`Archivo → Preferencias → Spotify Premium`**, pega tu **Client ID** y **Client Secret**, haz clic en **Guardar** y luego en **Conectar Spotify OAuth**.
3. **Protección de espectador activo y “Still Watching”:**
   - Los espectadores deben acumular puntos de `Min Activity` (chatear, dar me gusta, enviar regalos o seguir) antes de que se acepte `!sr <canción>`.
   - Al avanzar a la siguiente canción, TTL ADVANCE verifica si quien la pidió estuvo activo dentro de `Still Watching (min)` (predeterminado `10 min`) y omite automáticamente a quienes ya no están activos.

---

## 5. TTS por audio de OBS y addon opcional de voz neuronal con IA

- **TTS integrado (0 MB de RAM extra):** se reproduce dentro de tu Browser Source unificado de OBS (`overlays/scene.html`) usando la síntesis de voz nativa; no necesitas cables de audio virtuales.
- **Panic Mute de apagado duro en `<10 ms`:** al hacer clic en **Saltar / Silenciar TTS** (encabezado del chat), **Silenciar** (panel `Control de Directo`) o **PANIC MUTE TTS** (SteamVR HUD), la voz se cancela de inmediato a mitad de palabra y se limpia la cola.
- **Addon opcional de voz neuronal con IA (`addons/ai-tts-edge/`):**
  ```powershell
  pip install edge-tts websockets
  python addons/ai-tts-edge/ai_tts.py
  ```
  Escucha `!ai <texto>` en el chat, genera un MP3 neuronal (sin GPU local), lo sube localmente y lo reproduce limpiamente a través de OBS.

---

## 6. Live Buddies (GIF / WebP y niveles de evolución por regalos)

Agrega un widget **Live Buddies** en Overlay Studio (`http://127.0.0.1:17845/editor`):
- Sube un GIF/WebP animado predeterminado o un sprite PNG.
- Agrega **Niveles de evolución por regalos** (`Min Coins`, `GIF/Sprite`, `Font`, `Name Color`) para que los buddies de tus espectadores evolucionen automáticamente a medida que donan durante el directo.
- Comandos de chat: `!jump`, `!dance`. Los buddies inactivos desaparecen automáticamente después de `Stay (s)`.

---

## 7. Addon independiente SteamVR HUD (sin OVR Toolkit)

### Uso del HUD independiente

![Preferencias del VR HUD](../screenshots/preferences-vr-hud.png)

Configura el acoplamiento predeterminado, la opacidad, el tamaño físico, el tamaño del texto y el número de filas en **Preferencias → VR HUD**. Elige **OSC y VR → Launch standalone HUD** para abrirlo directamente en SteamVR. Usa la API `IVROverlay` de OpenVR.

Instala las dependencias de Python una sola vez si es necesario. También puedes iniciar el HUD desde la carpeta del proyecto:

```powershell
python -m pip install openvr pillow websockets glfw PyOpenGL
python addons/steamvr-hud/steamvr_hud.py
```

El panel muestra el chat en vivo, el reloj local, el estado del directo en OBS y la cola de peticiones de canciones. Los botones controlan la reproducción y el volumen de Spotify, detienen la voz, silencian el micrófono de OBS y cambian el acoplamiento del panel.

### Colocación y operación del panel

- **Place** alterna entre muñeca izquierda/derecha, mano izquierda/derecha, torso, visor y mundo. La colocación en el torso estima la posición del cuerpo a partir del seguimiento del visor; no requiere un tracker. Este menú también tiene controles de opacidad solo para la sesión; Preferencias define el valor predeterminado guardado.
- Para fijar el panel exactamente donde quieres, usa **Grab panel** con el panel de SteamVR cerrado. Apunta al botón, mantén presionado el gatillo, mueve el control y suéltalo. El panel queda fijo en ese lugar durante la sesión actual del HUD.
- El puntero del control sigue la superficie del panel. Presiona y suelta el gatillo sobre el mismo botón para activarlo. En los modos de muñeca o mano, usa el control opuesto.
- El HUD no pone a VRChat en modo de entrada del panel. VRChat puede seguir recibiendo el gatillo mientras el panel de SteamVR esté cerrado.
