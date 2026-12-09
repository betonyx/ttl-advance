# Local Overlay Studio & Unified OBS Scene Guide

TTL ADVANCE keeps the main desktop app pure native Rust (`egui`, ~25–40 MB RAM) while serving a full **StreamElements-style 9:16 Overlay Studio** locally at `http://127.0.0.1:17845/editor`.

![Overlay Studio editor](../screenshots/overlay-studio-editor.png)

> **0 MB Extra RAM While Live:** Open the Overlay Studio only when designing or tweaking scenes, click **Save Live**, then close the browser tab. OBS renders your scene directly from a single local Browser Source URL.

---

## 1. One Unified OBS Link per Scene Preset

1. In **TTL ADVANCE → OSC & Overlays**, click **Open Overlay Studio**.
2. Select or create a Scene Preset (e.g., `INICIO`, `GAMING`) and click **Copy OBS Link**:
   ```text
   http://127.0.0.1:17845/overlay?preset=INICIO
   ```
3. In **OBS Studio**, add **one** Browser Source per scene:
   - **URL:** `http://127.0.0.1:17845/overlay?preset=INICIO`
   - **Width:** `1080` · **Height:** `1920`
   - **Audio:** Controlled natively in OBS Mixer (no virtual audio device required).
4. Whenever you click **Save Live** in the Studio, OBS hot-reloads the layout and styles automatically.

---

## 2. Studio Features

- **3-Column Responsive Layout:** Left (**Drag-to-reorder Layers**, **Position/Size/Style**, **Typography**), Center (**9:16 Live Preview Canvas** with TikTok Top Bar & Chat/Caption Safe Zones), Right (**Dedicated Settings & AlertBox Inspector**).
- **60 FPS CPU-Friendly Canvas:** Uses `setPointerCapture` + `requestAnimationFrame` + `transform: translate3d(...)` so dragging and **8-way side/corner resizing** stay smooth even with browser Hardware Acceleration disabled.
- **Illustrator-Style Smart Snap Guides:** Magnetic alignment lines snap to canvas center X/Y, Safe Zone edges, and other widgets' edges/centers.
- **StreamElements-Style AlertBox:**
  - Separate toggles & per-event settings for **Follower**, **Subscriber**, **Gift**, and **Goal Reached**.
  - **Direct Media Upload:** Upload GIF/PNG/WebP images and MP3/WAV/OGG audio directly from your PC into `./overlay_assets/` (max 15 MB per file) with live thumbnail and audio playback preview.
  - **3 Layouts:** `Overlap`, `Row`, `Column`.
  - **Animation Settings:** Full Enter/Exit animation suite (`Fade`, `Slide`, `Zoom`, `Bounce`, `Flip`, `Rotate`, `Roll`, `LightSpeed`), durations, separate Text Enter animation, and `Show Text After` delay.
  - **Tiered & Random Variations:** Trigger custom GIFs/audio/messages when `amount >= X`, `amount == X`, or by `Chance %`.
- **Widgets Included:** `AlertBox`, multiple independent `Stream Goals` (**Progress Bar**, **Circular %**, **2D Physics Gift Jar** with per-goal target, type, and optional `Auto Level-Up`), `Leaderboards` (**Top 1–10** across `Gifts`, `Likes`, `Watch Time`, `Mixed`), `Music Queue` (Now Playing + next 2 songs), `Song Request Status Banner` (auto-switches Open/Closed text with the `Start Live` toggle), `Live Buddies` (GIF/WebP sprites + **Gift Evolution Tiers** + `!jump`/`!dance`), `Labels` (`Latest Follower`, `Total Followers`, `Latest Gifter`, `Top Gifter`), and `Static / Custom HTML & CSS`.
- **1:1 In-Canvas Emulation:** Use **Emulate** with `Preview live on OBS` unchecked to preview real animations inside the editor canvas without firing on stream, or check it to test live in OBS.
- **Preset Backup & Sharing:** Use **Export** / **Import** in the top bar to save or share `.ttl-overlay.json` scene presets.

---

## 3. Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Arrow Keys` | Nudge selected widget by `1 px` |
| `Shift + Arrow Keys` | Nudge selected widget by `10 px` |
| `Ctrl + Z` / `Ctrl + Y` | Undo / Redo |
| `Ctrl + D` | Duplicate selected widget |
| `Delete` | Remove selected widget |
| `Ctrl + S` | Save & Push Live to OBS |
