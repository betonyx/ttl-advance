# Guía de compilación y empaquetado para release

[English](../en/RELEASE_PACKAGING.md) · **Español (México)** · [日本語](../ja/RELEASE_PACKAGING.md) · [简体中文](../zh-CN/RELEASE_PACKAGING.md)

## 1. Verificación previa al release

Ejecuta todas las comprobaciones antes de etiquetar una release de GitHub:

```powershell
cd "TTL ADVANCE"
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

También puedes generar el ZIP portátil con un solo comando:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package-release.ps1 -Version 0.1.0
```

---

## 2. Estructura de la carpeta de release portátil

Empaqueta los siguientes archivos en un solo ZIP (por ejemplo, `ttl-advance-v0.1.0-windows-x86_64.zip`):

```text
ttl-advance/
├── ttl-advance.exe            # desde target/release/ttl-advance.exe
├── LICENSE                    # licencia MIT
├── README.md
├── overlays/                  # Overlay Studio local + escena unificada para OBS
│   ├── animations.css
│   ├── editor.html
│   └── scene.html
├── scripts/
│   └── tiktok_bridge.py       # puente TikTokLive de solo lectura
├── extension/                 # Browser Bridge MV3 de bajo consumo (sin empaquetar)
│   ├── manifest.json
│   ├── rules.json
│   ├── background.js
│   ├── content.js
│   ├── popup.html
│   └── popup.js
└── addons/
    ├── steamvr-hud/           # addon SteamVR IVROverlay independiente
    └── ai-tts-edge/           # addon opcional de voz neuronal con IA
```

> **Nunca incluyas** `ttl_advance.toml`, `profiles/`, `mod_log.json`, `overlay_presets.json`, `spotify_tokens.json` ni `overlay_assets/` personales en los ZIP públicos.

---

## 3. Etiqueta en Git y publicación

```powershell
git add .
git commit -m "chore(release): prepare v0.1.0 release and complete GitHub documentation"
git tag -a v0.1.0 -m "TTL ADVANCE v0.1.0"
git push -u origin main --tags
```

Después, en GitHub:

1. Abre **Releases → Draft a new release**.
2. Selecciona la etiqueta `v0.1.0`.
3. Adjunta el ZIP generado por `scripts/package-release.ps1`.
4. Pega las notas de la versión y publica.
