# Screenshot Checklist for GitHub

Use this checklist to capture the images that make the GitHub landing page and release notes useful. Store final files in `docs/screenshots/` and reference them from the READMEs.

## 1. Capture Rules

- **Format:** PNG, sRGB, no transparency for UI captures.
- **Desktop app:** capture at `1920x1080` (or `2560x1440`) with Windows display scaling at `100%`.
- **Overlay Studio:** capture the browser at `1600x1000` or larger so the 9:16 canvas is readable.
- **Privacy:** hide or replace real `@handles`, viewer names, avatars, tokens, OBS passwords, and Spotify client secrets. Use the built-in **Simulator** and demo names.
- **Consistency:** use the **Onyx** design pack for the main set, then add one `Celestial` and one `OLED` variant if space allows.
- **Weight:** keep each file under `2 MB`; optimize with `pngquant` or `oxipng`.
- **Naming:** `feature-name.png`, plus a locale suffix for translated UI: `feature-name.es-MX.png`, `.ja.png`, `.zh-CN.png`.

## 2. Required Screenshots

| # | File name | What to show | Used in |
| :---: | :--- | :--- | :--- |
| 1 | `hero-main-window.png` | Full app, docked `Chat` + `Song Request` + `Start Live` + `OSC & VR`, OBS status bar live. | README hero |
| 2 | `chat-moderation.png` | Chat close-up with 4 px side stripes, `[MOD]`/`[ME]` badges, inline Mute/Ban buttons, pinned composer. | README feature grid |
| 3 | `start-live-panel.png` | `Start Live` panel with `AutoMod Running`, TTS toggle, overlay/TTS volume, song request state. | README feature grid |
| 4 | `preferences-general.png` | `File → Preferences → General & Language` with handle, language, profiles. | User Manual |
| 5 | `preferences-design-packs.png` | Design packs and chat side-stripe color editor. | User Manual |
| 6 | `preferences-spotify.png` | Spotify OAuth fields, viewer request rules, banned songs. | User Manual |
| 7 | `preferences-moderation.png` | Trusted mods, write cooldown, announcements, circuit-breaker notes. | User Manual |
| 8 | `preferences-vr-hud.png` | VR HUD text size, rows, opacity, physical size, attachment. | User Manual |
| 9 | `overlay-studio-editor.png` | 3-column Overlay Studio with 9:16 canvas, layers, inspector. | README / Overlay guide |
| 10 | `overlay-alertbox.png` | AlertBox inspector with event toggles, media upload, animations, variations. | Overlay guide |
| 11 | `overlay-goals.png` | Progress bar, circular %, and 2D physics gift jar goals on the canvas. | Overlay guide |
| 12 | `overlay-leaderboards-buddies.png` | Top 1–10 leaderboard and Live Buddies sprites with evolution tiers. | Overlay guide |
| 13 | `obs-scene.png` | OBS scene using one `1080x1920` Browser Source pointed at `/overlay?preset=...`. | Quick Start |
| 14 | `osc-router.png` | OSC panel with VRChat preset loaded and an enabled rule. | OSC guide |
| 15 | `steamvr-hud.png` | SteamVR HUD visible in a VR view: chat, clock, OBS status, song controls. | README / User Manual |
| 16 | `steamvr-hud-placement.png` | Placement menu: wrist, hand, torso, headset, world, opacity, Grab panel. | User Manual |
| 17 | `extension-popup.png` | Browser extension popup showing version and `Connected · Live tab ready`. | Architecture guide |
| 18 | `event-bus-status.png` | `http://127.0.0.1:17845/api/status` JSON in a browser (redact tokens). | Addon guide |
| 19 | `release-assets.png` | GitHub Release page with the portable `.zip`, source archives, checksum. | Release guide |
| 20 | `architecture-diagram.png` | Clean diagram of video/read/write planes (export at `1600x900`). | Architecture guide |

## 3. Optional Screenshots

| File name | What to show |
| :--- | :--- |
| `theme-celestial.png` | Main window with the `Celestial` light design pack. |
| `theme-oled.png` | Main window with the `OLED` design pack. |
| `offline-simulator.png` | Simulator tab firing chat, gift, follow, and goal events. |
| `song-queue.png` | Song request queue with Now Playing, Skip, Ban, and volume controls. |
| `tts-settings.png` | `TTS & Voice Models` preferences with the Edge AI addon. |
| `mod-log.png` | `Muted / Banned` panel showing the local audit log. |

## 4. GitHub Social Preview

Create one image at **`1280x640`** named `social-preview.png`:

- Left: TTL ADVANCE wordmark.
- Right: a cropped `hero-main-window.png`.
- Bottom line: `MIT · Rust · OBS-ready · Low RAM`.
- Upload it under **Repository → Settings → General → Social preview**.

## 5. Translated Variants

For each language README, capture at least the hero and chat screenshots after switching the UI language:

| Language | Files |
| :--- | :--- |
| Español (MX) | `hero-main-window.es-MX.png`, `chat-moderation.es-MX.png` |
| 日本語 | `hero-main-window.ja.png`, `chat-moderation.ja.png` |
| 简体中文 | `hero-main-window.zh-CN.png`, `chat-moderation.zh-CN.png` |

## 6. Final Link Check

Before publishing:

```powershell
# Every image referenced in a Markdown file must exist.
Get-ChildItem README*.md, docs -Recurse -Filter *.md |
  Select-String -Pattern '!\[[^\]]*\]\(([^)]+)\)' |
  ForEach-Object { $_.Matches.Groups[1].Value }
```

Confirm no personal data, tokens, or live viewer names remain in any capture.
