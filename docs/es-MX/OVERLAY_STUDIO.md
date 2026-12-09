# Overlay Studio local y guía de escena unificada para OBS

[English](../en/OVERLAY_STUDIO.md) · **Español (México)** · [日本語](../ja/OVERLAY_STUDIO.md) · [简体中文](../zh-CN/OVERLAY_STUDIO.md)

TTL ADVANCE mantiene la app de escritorio en Rust nativo puro (`egui`, ~25–40 MB de RAM) mientras sirve localmente un **Overlay Studio 9:16 estilo StreamElements** en `http://127.0.0.1:17845/editor`.

![Editor de Overlay Studio](../screenshots/overlay-studio-editor.png)

> **0 MB de RAM extra durante el directo:** abre Overlay Studio solo cuando diseñes o ajustes escenas, haz clic en **Save Live** y cierra la pestaña del navegador. OBS renderiza tu escena directamente desde una sola URL de Browser Source local.

---

## 1. Un solo enlace de OBS por preset de escena

1. En **TTL ADVANCE → OSC y Overlays**, haz clic en **Abrir Overlay Studio**.
2. Selecciona o crea un preset de escena (por ejemplo, `INICIO`, `GAMING`) y haz clic en **Copy OBS Link**:
   ```text
   http://127.0.0.1:17845/overlay?preset=INICIO
   ```
3. En **OBS Studio**, agrega **un** Browser Source por escena:
   - **URL:** `http://127.0.0.1:17845/overlay?preset=INICIO`
   - **Ancho:** `1080` · **Alto:** `1920`
   - **Audio:** se controla de forma nativa en el mezclador de OBS (no se requiere dispositivo de audio virtual).
4. Cada vez que hagas clic en **Save Live** en el Studio, OBS recarga automáticamente el diseño y los estilos.

---

## 2. Funciones del Studio

- **Diseño responsivo de 3 columnas:** izquierda (**capas arrastrables**, **posición/tamaño/estilo**, **tipografía**), centro (**lienzo de vista previa 9:16** con barra superior de TikTok y zonas seguras de chat/caption), derecha (**ajustes dedicados e inspector de AlertBox**).
- **Lienzo de 60 FPS amigable con la CPU:** usa `setPointerCapture` + `requestAnimationFrame` + `transform: translate3d(...)` para que el arrastre y el **redimensionado de 8 direcciones** se mantengan fluidos incluso con la aceleración por hardware del navegador desactivada.
- **Guías magnéticas estilo Illustrator:** líneas de alineación que se ajustan al centro X/Y del lienzo, a los bordes de las zonas seguras y a los bordes/centros de otros widgets.
- **AlertBox estilo StreamElements:**
  - Interruptores y ajustes independientes por evento para **Follower**, **Subscriber**, **Gift** y **Goal Reached**.
  - **Carga directa de medios:** sube imágenes GIF/PNG/WebP y audio MP3/WAV/OGG directamente desde tu PC a `./overlay_assets/` (máximo 15 MB por archivo) con miniatura y vista previa de audio en vivo.
  - **3 diseños:** `Overlap`, `Row`, `Column`.
  - **Animaciones:** suite completa de entrada/salida (`Fade`, `Slide`, `Zoom`, `Bounce`, `Flip`, `Rotate`, `Roll`, `LightSpeed`), duraciones, animación de texto de entrada por separado y retardo `Show Text After`.
  - **Variaciones por nivel y aleatorias:** dispara GIFs, audio o mensajes personalizados cuando `amount >= X`, `amount == X` o por `Chance %`.
- **Widgets incluidos:** `AlertBox`, varias **Stream Goals** independientes (**barra de progreso**, **% circular**, **frasco de regalos con física 2D** con objetivo, tipo y `Auto Level-Up` opcional), **Leaderboards** (**Top 1–10** de `Gifts`, `Likes`, `Watch Time`, `Mixed`), **Music Queue** (Now Playing + siguientes 2 canciones), **Banner de estado de peticiones** (cambia automáticamente entre abierto/cerrado con el interruptor de `Control de Directo`), **Live Buddies** (sprites GIF/WebP + **niveles de evolución por regalos** + `!jump`/`!dance`), **Labels** (`Latest Follower`, `Total Followers`, `Latest Gifter`, `Top Gifter`) y **HTML/CSS estático o personalizado**.
- **Emulación 1:1 en el lienzo:** usa **Emulate** con `Preview live on OBS` desmarcado para previsualizar animaciones reales dentro del editor sin dispararlas en el directo, o márcalo para probarlas en vivo en OBS.
- **Respaldo y uso compartido de presets:** usa **Export** / **Import** en la barra superior para guardar o compartir presets `.ttl-overlay.json`.

---

## 3. Atajos de teclado

| Atajo | Acción |
| :--- | :--- |
| `Flechas` | Mueve el widget seleccionado `1 px` |
| `Shift + Flechas` | Mueve el widget seleccionado `10 px` |
| `Ctrl + Z` / `Ctrl + Y` | Deshacer / Rehacer |
| `Ctrl + D` | Duplicar el widget seleccionado |
| `Delete` | Eliminar el widget seleccionado |
| `Ctrl + S` | Guardar y publicar en vivo en OBS |
