# Release Build & Packaging Guide

## 1. Pre-Release Verification

Run all checks before tagging a GitHub release:

```powershell
cd "TTL ADVANCE"
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

---

## 2. Portable Release Folder Layout

Package the following files into a single zip (e.g. `ttl-advance-v0.1.0-windows-x86_64.zip`):

```text
ttl-advance/
├── ttl-advance.exe            # from target/release/ttl-advance.exe
├── LICENSE                    # MIT License
├── README.md
├── overlays/                  # Local Overlay Studio + Unified OBS Scene
│   ├── animations.css
│   ├── editor.html
│   └── scene.html
├── scripts/
│   └── tiktok_bridge.py       # Read-only TikTokLive bridge
├── extension/                 # Unpacked MV3 Low-RAM Browser Bridge
│   ├── manifest.json
│   ├── rules.json
│   ├── background.js
│   ├── content.js
│   ├── popup.html
│   └── popup.js
└── addons/
    ├── steamvr-hud/           # Standalone SteamVR IVROverlay addon
    └── ai-tts-edge/           # Optional neural AI voice addon
```

> **Never include** `ttl_advance.toml`, `profiles/`, `mod_log.json`, `overlay_presets.json`, `spotify_tokens.json`, or personal `overlay_assets/` in public release zips.

---

## 3. Git Tag & Publish

```powershell
git add .
git commit -m "chore(release): prepare v0.1.0 release and complete GitHub documentation"
git tag -a v0.1.0 -m "TTL ADVANCE v0.1.0"
git push -u origin main --tags
```
