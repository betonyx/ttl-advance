# リリースビルドとパッケージングガイド

[English](../en/RELEASE_PACKAGING.md) · [Español (México)](../es-MX/RELEASE_PACKAGING.md) · **日本語** · [简体中文](../zh-CN/RELEASE_PACKAGING.md)

## 1. リリース前の検証

GitHub リリースにタグを付ける前に、すべてのチェックを実行します:

```powershell
cd "TTL ADVANCE"
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

ポータブル ZIP は 1 つのコマンドでも生成できます:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package-release.ps1 -Version 0.1.0
```

---

## 2. ポータブルリリースフォルダの構成

次のファイルを 1 つの ZIP にまとめます（例: `ttl-advance-v0.1.0-windows-x86_64.zip`）:

```text
ttl-advance/
├── ttl-advance.exe            # target/release/ttl-advance.exe から
├── LICENSE                    # MIT ライセンス
├── README.md
├── overlays/                  # ローカルオーバーレイスタジオ + 統合 OBS シーン
│   ├── animations.css
│   ├── editor.html
│   └── scene.html
├── scripts/
│   └── tiktok_bridge.py       # 読み取り専用 TikTokLive ブリッジ
├── extension/                 # 未パッケージの低メモリ MV3 ブラウザブリッジ
│   ├── manifest.json
│   ├── rules.json
│   ├── background.js
│   ├── content.js
│   ├── popup.html
│   └── popup.js
└── addons/
    ├── steamvr-hud/           # 単体 SteamVR IVROverlay アドオン
    └── ai-tts-edge/           # 任意の AI ニューラルボイスアドオン
```

> **公開 ZIP に含めてはいけないもの:** `ttl_advance.toml`、`profiles/`、`mod_log.json`、`overlay_presets.json`、`spotify_tokens.json`、個人的な `overlay_assets/`。

---

## 3. Git タグと公開

```powershell
git add .
git commit -m "chore(release): prepare v0.1.0 release and complete GitHub documentation"
git tag -a v0.1.0 -m "TTL ADVANCE v0.1.0"
git push -u origin main --tags
```

その後 GitHub で:

1. **Releases → Draft a new release** を開きます。
2. タグ `v0.1.0` を選択します。
3. `scripts/package-release.ps1` で生成した ZIP を添付します。
4. リリースノートを貼り付けて公開します。
