# TTL ADVANCE ドキュメント

[English](../README.md) · [Español (México)](../es-MX/README.md) · **日本語** · [简体中文](../zh-CN/README.md)

TTL ADVANCE は、OBS Studio 向けの軽量で MIT ライセンスの TikTok Live コンパニオンです。ドキュメントは言語ごとに整理されており、各ページを個別に保守・レビューできます。

---

## 1. ここから始める

| ガイド | 内容 | リンク |
| :--- | :--- | :---: |
| **ユーザーマニュアル** | ウィンドウ構成、テーマ、言語、チャットとモデレーション、Spotify、TTS、Live Buddies、SteamVR HUD | [読む](USER_MANUAL.md) |
| **アーキテクチャと安全モデル** | 読み取りプレーン、書き込みプレーン、モデレーション制御、ローカル Event Bus | [読む](ARCHITECTURE.md) |
| **オーバーレイスタジオ** | 9:16 キャンバス、レイヤー、AlertBox、目標、リーダーボード、OBS リンク | [読む](OVERLAY_STUDIO.md) |
| **OSC ガイド** | UDP OSC 1.0 ルーター、VRChat プリセット、パルス、レート制限 | [読む](OSC_GUIDE.md) |
| **アドオンプロトコル v1** | WebSocket イベント、REST 制御 API、アドオンマニフェスト | [読む](ADDON_PROTOCOL.md) |
| **リリースとパッケージング** | リリース前チェック、ポータブル ZIP 構成、Git タグ手順 | [読む](RELEASE_PACKAGING.md) |
| **スクリーンショット一覧** | GitHub README とリリースに必要な画像 | [読む](SCREENSHOTS.md) |

> **正本:** 英語ページが基準です。機能を変更したら、まず英語を更新し、その後に他言語へ反映してください。

---

## 2. リポジトリ構成

```text
TTL ADVANCE/
├── src/                 # Rust アプリ: UI、取り込み、モデレーション、OBS、OSC、Event Bus、Spotify、TTS
├── scripts/             # 読み取り専用 TikTokLive Python ブリッジ + リリースパッケージング
├── extension/           # 低メモリ MV3 ブラウザブリッジ（動画ブロック + 書き込み）
├── overlays/            # OBS 用統合 1080x1920 シーン + ローカルオーバーレイスタジオ
├── addons/              # SteamVR HUD と任意の AI TTS アドオン
└── docs/                # このドキュメント（en, es-MX, ja, zh-CN）
```

---

## 3. 翻訳状況

| ページ | English | Español (MX) | 日本語 | 简体中文 |
| :--- | :---: | :---: | :---: | :---: |
| README（GitHub トップ） | ✅ | ✅ | ✅ | ✅ |
| ユーザーマニュアル | ✅ | ✅ | ✅ | ✅ |
| アーキテクチャ | ✅ | ✅ | ✅ | ✅ |
| オーバーレイスタジオ | ✅ | ✅ | ✅ | ✅ |
| OSC ガイド | ✅ | ✅ | ✅ | ✅ |
| アドオンプロトコル | ✅ | ✅ | ✅ | ✅ |
| リリースとパッケージング | ✅ | ✅ | ✅ | ✅ |

---

## 4. ドキュメントへの貢献

1. 見出し、表、コードブロックの構造を全言語で揃えてください。
2. ファイルパス、JSON キー、CLI フラグ、`127.0.0.1:17845`、`ttl-advance.exe` などの識別子は翻訳しないでください。
3. メニュー名とボタンには `src/i18n.rs` の公式 UI ラベルを使用してください。
4. スクリーンショットは言語ごとに異なります。`chat-panel.ja.png` のようにロケール接尾辞を付けてください。
5. プルリクエストを作成する前にリンクを確認してください（[SCREENSHOTS.md](SCREENSHOTS.md) のチェックリスト参照）。
