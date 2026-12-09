# 发布构建与打包指南

[English](../en/RELEASE_PACKAGING.md) · [Español (México)](../es-MX/RELEASE_PACKAGING.md) · [日本語](../ja/RELEASE_PACKAGING.md) · **简体中文**

## 1. 发布前验证

在给 GitHub 发布打标签之前运行所有检查：

```powershell
cd "TTL ADVANCE"
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

也可以用一条命令生成便携 ZIP：

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package-release.ps1 -Version 0.1.0
```

---

## 2. 便携发布文件夹结构

将以下文件打包成一个 ZIP（例如 `ttl-advance-v0.1.0-windows-x86_64.zip`）：

```text
ttl-advance/
├── ttl-advance.exe            # 来自 target/release/ttl-advance.exe
├── LICENSE                    # MIT 许可证
├── README.md
├── overlays/                  # 本地 Overlay Studio + 统一 OBS 场景
│   ├── animations.css
│   ├── editor.html
│   └── scene.html
├── scripts/
│   └── tiktok_bridge.py       # 只读 TikTokLive 桥接
├── extension/                 # 未打包的低内存 MV3 浏览器桥接
│   ├── manifest.json
│   ├── rules.json
│   ├── background.js
│   ├── content.js
│   ├── popup.html
│   └── popup.js
└── addons/
    ├── steamvr-hud/           # 独立 SteamVR IVROverlay 插件
    └── ai-tts-edge/           # 可选 AI 神经语音插件
```

> **切勿包含** `ttl_advance.toml`、`profiles/`、`mod_log.json`、`overlay_presets.json`、`spotify_tokens.json` 或个人 `overlay_assets/` 到公开 ZIP 中。

---

## 3. Git 标签与发布

```powershell
git add .
git commit -m "chore(release): prepare v0.1.0 release and complete GitHub documentation"
git tag -a v0.1.0 -m "TTL ADVANCE v0.1.0"
git push -u origin main --tags
```

然后在 GitHub 中：

1. 打开 **Releases → Draft a new release**。
2. 选择标签 `v0.1.0`。
3. 附上 `scripts/package-release.ps1` 生成的 ZIP。
4. 粘贴发布说明并发布。
