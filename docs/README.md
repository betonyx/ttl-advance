# TTL ADVANCE Documentation

**English** · [Español (México)](es-MX/README.md) · [日本語](ja/README.md) · [简体中文](zh-CN/README.md)

![TTL ADVANCE main window](screenshots/hero-main-window.png)

TTL ADVANCE is a lightweight, MIT-licensed TikTok Live companion for OBS Studio. Documentation is organized by language so every page can be maintained and reviewed independently.

---

## 1. Start Here

| Guide | What it covers | English | Español (MX) | 日本語 | 简体中文 |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **User Manual** | Window layout, themes, languages, chat & moderation, Spotify, TTS, Live Buddies, SteamVR HUD | [EN](en/USER_MANUAL.md) | [ES](es-MX/USER_MANUAL.md) | [JA](ja/USER_MANUAL.md) | [ZH](zh-CN/USER_MANUAL.md) |
| **Architecture & Safety Model** | Read plane, write plane, moderation gates, local Event Bus | [EN](en/ARCHITECTURE.md) | [ES](es-MX/ARCHITECTURE.md) | [JA](ja/ARCHITECTURE.md) | [ZH](zh-CN/ARCHITECTURE.md) |
| **Overlay Studio** | 9:16 canvas, layers, AlertBox, goals, leaderboards, OBS link | [EN](en/OVERLAY_STUDIO.md) | [ES](es-MX/OVERLAY_STUDIO.md) | [JA](ja/OVERLAY_STUDIO.md) | [ZH](zh-CN/OVERLAY_STUDIO.md) |
| **OSC Guide** | UDP OSC 1.0 router, VRChat preset, pulses, rate limits | [EN](en/OSC_GUIDE.md) | [ES](es-MX/OSC_GUIDE.md) | [JA](ja/OSC_GUIDE.md) | [ZH](zh-CN/OSC_GUIDE.md) |
| **Addon Protocol v1** | WebSocket events, REST control API, addon manifests | [EN](en/ADDON_PROTOCOL.md) | [ES](es-MX/ADDON_PROTOCOL.md) | [JA](ja/ADDON_PROTOCOL.md) | [ZH](zh-CN/ADDON_PROTOCOL.md) |
| **Release & Packaging** | Pre-release checks, portable zip layout, git tag flow | [EN](en/RELEASE_PACKAGING.md) | [ES](es-MX/RELEASE_PACKAGING.md) | [JA](ja/RELEASE_PACKAGING.md) | [ZH](zh-CN/RELEASE_PACKAGING.md) |
| **Screenshot checklist** | Captures required for the GitHub README and releases | [EN](SCREENSHOTS.md) | [ES](es-MX/SCREENSHOTS.md) | [JA](ja/SCREENSHOTS.md) | [ZH](zh-CN/SCREENSHOTS.md) |

> **Canonical source:** the English pages are the source of truth. When a feature changes, update English first, then mirror the change in the other languages.

---

## 2. Repository Map

```text
TTL ADVANCE/
├── src/                 # Rust app: UI, ingest, moderation, OBS, OSC, event bus, Spotify, TTS
├── scripts/             # Read-only TikTokLive Python bridge + release packaging
├── extension/           # MV3 Low-RAM Browser Bridge (video blocking + write plane)
├── overlays/            # Unified 1080x1920 OBS scene + local Overlay Studio
├── addons/              # SteamVR HUD and optional AI TTS addons
└── docs/                # This documentation (en, es-MX, ja, zh-CN)
```

---

## 3. Translation Status

| Page | English | Español (MX) | 日本語 | 简体中文 |
| :--- | :---: | :---: | :---: | :---: |
| README (GitHub landing) | ✅ | ✅ | ✅ | ✅ |
| User Manual | ✅ | ✅ | ✅ | ✅ |
| Architecture | ✅ | ✅ | ✅ | ✅ |
| Overlay Studio | ✅ | ✅ | ✅ | ✅ |
| OSC Guide | ✅ | ✅ | ✅ | ✅ |
| Addon Protocol | ✅ | ✅ | ✅ | ✅ |
| Release & Packaging | ✅ | ✅ | ✅ | ✅ |

---

## 4. Contributing to the Docs

1. Keep headings, tables, and code blocks structurally identical across languages.
2. Do not translate literal identifiers: file paths, JSON keys, CLI flags, `127.0.0.1:17845`, `ttl-advance.exe`.
3. Use the official UI labels from `src/i18n.rs` for menu names and buttons.
4. Screenshots are language-specific; name them with a locale suffix, e.g. `chat-panel.es-MX.png`.
5. Run a link check before opening a pull request (see the checklist in [SCREENSHOTS.md](SCREENSHOTS.md)).
