# TTL ADVANCE — User Manual

![TTL ADVANCE main window](../screenshots/hero-main-window.png)

## 1. Main Window & Menu Bar

TTL ADVANCE follows a clean, dockable **OBS Studio-style** desktop layout (~25–40 MB RAM):

- **`File`**
  - **Preferences…** — Opens the 2-column Settings modal (`General & Profiles`, `Design Packs & Language`, `Chat Side Colors`, `OBS Studio`, `Spotify Premium`, `Moderation`, `Addons`, plus per-addon tabs).
  - **Open Overlay Studio** — Launches `http://127.0.0.1:17845/editor` in your browser (close when live for 0 MB extra RAM).
  - **Save Profile / Load Profile / Save Profile As…** — Manage named configuration profiles saved in `./profiles/<name>.toml`.
- **`View`** — Toggle the bottom **OBS Status Bar** (`LIVE/OFFLINE | Kbps | FPS | Scene`) or **Reset Layout**.
- **`Panels`** — Show or hide any dockable panel (`Chat`, `Song Request`, `Start Live`, `OSC & VR`, `Moderation`, `Logs`).
- **`Help`** — Links to GitHub, Ko-fi, and About.

---

## 2. Design Packs & Languages (`File → Preferences → Design Packs & Language`)

![Design packs and language settings](../screenshots/preferences-design-packs.png)

- **Built-in Design Packs:**
  - **Onyx (Default):** Sleek dark UI (`#14151c` / `#fe2c55`).
  - **Celestial (White):** High-clarity light UI.
  - **OLED (Pure Black):** True `#000000` background for OLED monitors.
- **Custom Addon Design Packs:** Drop a `theme.toml` inside `addons/<your-pack>/theme.toml` and click **Reload Addon Themes**:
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
- **Supported Languages:** `English (US)`, `Español (México)`, `日本語`, `简体中文`, `繁體中文`.

---

## 3. Chat, Moderation & `Start Live` Panel

| Chat | Live controls |
| :---: | :---: |
| ![Chat and moderation](../screenshots/chat-moderation.png) | ![Live controls and audio](../screenshots/start-live-panel.png) |

- **Chat Panel:**
  - Top bar shows live **Coins · Viewers · Likes · Follows**, **TTS: ON/OFF**, and **Skip / Mute TTS**.
  - Each row has a customizable **4px left side color stripe** (configured in `Preferences → Chat Side Colors`) for Non-Followers, Followers, `[MOD]`, `[ME]` Streamer, Fanclub/Subs, Gifts, and Follows—keeping message text clean and readable.
  - Viewer comments include inline **Mute** (`Silenciar - LIVE completo`) and **Ban** (`Bloquear`) buttons.
  - The bottom **Type message** input stays pinned while scrolling and supports local `@user !mute [reason]` / `@user !ban [reason]` commands.
- **`Start Live` Panel:**
  - **Start Live / Stop Live** — Starts or stops the strictly read-only TikTok ingest (`Option A`).
  - **Open Live Tab** — Opens `www.tiktok.com/@<handle>/live` with the Low-RAM MV3 extension auto-paired; turns green **`AutoMod Running`** once ready (`Option B`).
  - **Song Request: ON/OFF** — Opens/closes `!sr` requests and automatically updates the **Song Request Banner** in OBS.
  - **TTS: ON/OFF** — Enables/disables OBS-Audio TTS.
  - **Overlay Volume & TTS Volume** — Quick sliders with instant mute buttons.

![Moderation and main-account safety settings](../screenshots/preferences-moderation.png)

---

## 4. Spotify Premium Song Requests (Active Viewer Check)

![Spotify Premium and song request rules](../screenshots/preferences-spotify.png)

1. Create a Spotify App at the Spotify Developer Dashboard and set the Redirect URI to:
   ```text
   http://127.0.0.1:17845/api/spotify/callback
   ```
2. In **`File → Preferences → Spotify Premium`**, paste your **Client ID** and **Client Secret**, click **Save**, then click **Connect Spotify OAuth**.
3. **Active Viewer & Still Watching Protection:**
   - Viewers must earn `Min Activity` points (chatting, liking, gifting, or following) before `!sr <song>` is accepted.
   - When advancing to the next song, TTL ADVANCE checks whether the requester was active within `Still Watching (min)` (default `10 min`) and automatically skips inactive requesters.

---

## 5. OBS-Audio TTS & Optional AI Neural Voice Addon

- **Built-in TTS (0 MB extra RAM):** Plays directly inside your unified OBS Browser Source (`overlays/scene.html`) using native speech synthesis—no virtual audio cables needed.
- **Instant `<10 ms` Hard-Kill Panic Mute:** Clicking **Skip / Mute TTS** (Chat header), **Mute** (`Start Live` panel), or **PANIC MUTE TTS** (SteamVR HUD) immediately cancels speech mid-word and clears the queue.
- **Optional AI Neural Voice Addon (`addons/ai-tts-edge/`):**
  ```powershell
  pip install edge-tts websockets
  python addons/ai-tts-edge/ai_tts.py
  ```
  Listens for `!ai <text>` in chat, generates a neural MP3 (0 local GPU), uploads it locally, and plays it cleanly through OBS.

---

## 6. Live Buddies (GIF / WebP & Gift Evolution Tiers)

Add a **Live Buddies** widget in Overlay Studio (`http://127.0.0.1:17845/editor`):
- Upload a default animated GIF/WebP or PNG sprite.
- Add **Gift Evolution Tiers** (`Min Coins`, `GIF/Sprite`, `Font`, `Name Color`) so viewers' buddies automatically evolve as they donate during the stream.
- Chat commands: `!jump`, `!dance`. Idle buddies automatically despawn after `Stay (s)`.

---

## 7. Standalone SteamVR HUD Addon (No OVR Toolkit Required)

### Using the standalone HUD

![VR HUD preferences](../screenshots/preferences-vr-hud.png)

Set the default attachment, opacity, physical size, text size, and row count under **Preferences → VR HUD**. Choose **OSC & VR → Launch standalone HUD** to open it directly in SteamVR. It uses the OpenVR `IVROverlay` API.

Install the Python dependencies once if needed. You can also start the HUD from the project folder:

```powershell
python -m pip install openvr pillow websockets glfw PyOpenGL
python addons/steamvr-hud/steamvr_hud.py
```

The panel shows live chat, the local clock, OBS stream status, and the song request queue. Buttons control Spotify playback and volume, stop speech, mute the OBS microphone, and change the panel attachment.

### Placing and operating the panel

- **Place** switches between either wrist, either hand, torso, headset, and the room. Torso placement estimates body position from headset tracking. It does not require a tracker. This menu also has session-only opacity controls; Preferences sets the saved default.
- To pin the panel exactly where you want, use **Grab panel** while the SteamVR dashboard is closed. Aim at the button, hold the trigger, move the controller, then release. The panel stays fixed in that spot for the current HUD session.
- The controller pointer follows the surface of the panel. Press and release the trigger on the same button to activate it. In a wrist or hand mode, use the opposite controller.
- The HUD does not put VRChat into dashboard input mode. VRChat can still receive the trigger while the dashboard is closed.
