# Screenshot Checklist for GitHub

Use this checklist to track the images for the GitHub landing page and release notes. Final files live in `docs/screenshots/`.

## 1. Delivered Captures

These files are already committed and wired into the READMEs and manuals:

| File | Shows |
| :--- | :--- |
| `hero-main-window.png` | Full app with docked Chat, Song Request, OSC & VR, Moderation, Logs, and the OBS status bar. |
| `chat-moderation.png` | Chat panel with the live-stats header, composer, and moderation panel. |
| `start-live-panel.png` | Live Controls panel with TikTok, OBS, request, overlay-volume, and TTS-volume controls. |
| `overlay-studio-editor.png` | 3-column Overlay Studio with the 9:16 canvas, layers, and AlertBox inspector. |
| `preferences-general.png` | General & Language tab with channel, language, and profiles. |
| `preferences-design-packs.png` | Design Packs tab (Onyx, Celestial, OLED). |
| `preferences-spotify.png` | Spotify Premium tab with song-request rules and banned songs. |
| `preferences-moderation.png` | Moderation & main-account safety tab. |
| `preferences-vr-hud.png` | SteamVR HUD tab with attachment, opacity, size, and rows. |
| `theme-celestial.png` | Main window with the Celestial (light) design pack. |
| `theme-oled.png` | Main window with the OLED (pure black) design pack. |

## 2. Still Recommended

| # | File name | What to show | Used in |
| :---: | :--- | :--- | :--- |
| 1 | `overlay-alertbox.png` | AlertBox inspector with event toggles, media upload, animations, and variations. | Overlay guide |
| 2 | `overlay-goals.png` | Progress bar, circular %, and 2D physics gift jar goals. | Overlay guide |
| 3 | `overlay-leaderboards-buddies.png` | Top 1–10 leaderboard and Live Buddies with evolution tiers. | Overlay guide |
| 4 | `obs-scene.png` | OBS scene with one `1080x1920` Browser Source on `/overlay?preset=...`. | Quick Start |
| 5 | `osc-router.png` | OSC panel with the VRChat preset loaded and a rule enabled. | OSC guide |
| 6 | `steamvr-hud.png` | SteamVR HUD in VR: chat, clock, OBS status, and song controls. | README / Manual |
| 7 | `steamvr-hud-placement.png` | Placement menu: wrist, hand, torso, headset, world, opacity, Grab panel. | Manual |
| 8 | `extension-popup.png` | Extension popup with version and `Connected · Live tab ready`. | Architecture guide |
| 9 | `event-bus-status.png` | `/api/status` JSON in a browser (redact tokens). | Addon guide |
| 10 | `release-assets.png` | GitHub Release page with the portable ZIP, source archives, and checksum. | Release guide |
| 11 | `architecture-diagram.png` | Clean video/read/write plane diagram (`1600x900`). | Architecture guide |

## 3. Optional

| File name | What to show |
| :--- | :--- |
| `offline-simulator.png` | Simulator tab firing chat, gift, follow, and goal events. |
| `song-queue.png` | Song request queue with Now Playing, Skip, Ban, and volume. |
| `tts-settings.png` | `TTS & Voice Models` preferences with the Edge AI addon. |
| `mod-log.png` | `Muted / Banned` panel with the local audit log. |

## 4. Capture Rules

- **Format:** PNG, sRGB, no transparency for UI captures.
- **Desktop app:** `1920x1080` (or `2560x1440`) with Windows display scaling at `100%`.
- **Overlay Studio:** browser at `1600x1000` or larger so the 9:16 canvas is readable.
- **Privacy:** hide or replace real `@handles`, viewer names, avatars, tokens, OBS passwords, and Spotify client secrets. Use the built-in **Simulator** and demo names.
- **Consistency:** use the **Onyx** design pack for the main set, plus the Celestial and OLED variants.
- **Weight:** keep each file under `2 MB`; optimize with `pngquant` or `oxipng`.
- **Naming:** `feature-name.png`, plus a locale suffix for translated UI: `feature-name.es-MX.png`, `.ja.png`, `.zh-CN.png`.

## 5. GitHub Social Preview

Create one image at **`1280x640`** named `social-preview.png`:

- Left: TTL ADVANCE wordmark.
- Right: a cropped `hero-main-window.png`.
- Bottom line: `MIT · Rust · OBS-ready · Low RAM`.
- Upload it under **Repository → Settings → General → Social preview**.

## 6. Translated Variants (Future)

| Language | Files |
| :--- | :--- |
| Español (MX) | `hero-main-window.es-MX.png`, `chat-moderation.es-MX.png` |
| 日本語 | `hero-main-window.ja.png`, `chat-moderation.ja.png` |
| 简体中文 | `hero-main-window.zh-CN.png`, `chat-moderation.zh-CN.png` |

## 7. Final Link Check

```powershell
Get-ChildItem README*.md, docs -Recurse -Filter *.md |
  Select-String -Pattern '!\[[^\]]*\]\(([^)]+)\)' |
  ForEach-Object { $_.Matches.Groups[1].Value }
```

Confirm no personal data, tokens, or live viewer names remain in any capture.
