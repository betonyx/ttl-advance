# GitHub 用スクリーンショット一覧

[English](../SCREENSHOTS.md) · [Español (México)](../es-MX/SCREENSHOTS.md) · **日本語** · [简体中文](../zh-CN/SCREENSHOTS.md)

GitHub トップページとリリースノートを分かりやすくする画像を撮るためのチェックリストです。最終ファイルは `docs/screenshots/` に保存します。

## 0. 収録済みのキャプチャ

次のファイルは `docs/screenshots/` にあり、README とマニュアルにリンク済みです:

`hero-main-window.png`、`chat-moderation.png`、`start-live-panel.png`、`overlay-studio-editor.png`、`preferences-general.png`、`preferences-design-packs.png`、`preferences-spotify.png`、`preferences-moderation.png`、`preferences-vr-hud.png`、`theme-celestial.png`、`theme-oled.png`。

## 1. 撮影ルール

- **形式:** PNG、sRGB、UI キャプチャは透過なし。
- **デスクトップアプリ:** Windows の表示スケール `100%` で `1920x1080`（または `2560x1440`）。
- **オーバーレイスタジオ:** 9:16 キャンバスが読めるよう、ブラウザを `1600x1000` 以上でキャプチャ。
- **プライバシー:** 実際の `@handle`、視聴者名、アバター、トークン、OBS パスワード、Spotify クライアントシークレットを隠すか置き換えます。内蔵 **シミュレーター** とデモ名を使用してください。
- **一貫性:** メインセットは **Onyx** デザインパックを使用し、余裕があれば `Celestial` と `OLED` のバリエーションを追加します。
- **容量:** 各ファイルは `2 MB` 未満に抑え、`pngquant` や `oxipng` で最適化します。
- **命名:** `feature-name.png`、翻訳 UI は `feature-name.ja.png` のようにロケール接尾辞を付けます。

## 2. 必須スクリーンショット

| # | ファイル名 | 内容 | 使用箇所 |
| :---: | :--- | :--- | :--- |
| 1 | `hero-main-window.png` | `チャット` + `楽曲リクエスト` + `配信コントロール` + `OSC と VR` をドッキングしたアプリ全体。OBS ステータスバーはライブ。 | README ヒーロー |
| 2 | `chat-moderation.png` | 4 px ストライプ、`[MOD]`/`[ME]` バッジ、ミュート/BAN ボタン、固定入力欄を含むチャット拡大。 | 機能グリッド |
| 3 | `start-live-panel.png` | `ブリッジ準備完了`、TTS、音量、リクエスト状態を含む `配信コントロール`。 | 機能グリッド |
| 4 | `preferences-general.png` | ハンドル、言語、プロフィールを含む `ファイル → 設定 → 一般とプロフィール`。 | マニュアル |
| 5 | `preferences-design-packs.png` | デザインパックとチャット横ストライプ色エディター。 | マニュアル |
| 6 | `preferences-spotify.png` | Spotify OAuth 項目、リクエストルール、禁止曲。 | マニュアル |
| 7 | `preferences-moderation.png` | 信頼モデレーター、書き込みクールダウン、アナウンス。 | マニュアル |
| 8 | `preferences-vr-hud.png` | VR HUD のテキストサイズ、行数、不透明度、物理サイズ、アタッチメント。 | マニュアル |
| 9 | `overlay-studio-editor.png` | 9:16 キャンバス、レイヤー、インスペクターを備えた 3 列スタジオ。 | README / オーバーレイガイド |
| 10 | `overlay-alertbox.png` | イベントトグル、メディアアップロード、アニメーション、バリエーションを含む AlertBox インスペクター。 | オーバーレイガイド |
| 11 | `overlay-goals.png` | プログレスバー、円形 %、2D 物理ギフトジャーの目標。 | オーバーレイガイド |
| 12 | `overlay-leaderboards-buddies.png` | Top 1〜10 リーダーボードと進化ティア付き Live Buddies。 | オーバーレイガイド |
| 13 | `obs-scene.png` | `/overlay?preset=...` を指す 1 つの `1080x1920` Browser Source を使う OBS シーン。 | クイックスタート |
| 14 | `osc-router.png` | VRChat プリセットを読み込んだ OSC パネルと有効なルール。 | OSC ガイド |
| 15 | `steamvr-hud.png` | VR 内の SteamVR HUD: チャット、時計、OBS 状態、楽曲操作。 | README / マニュアル |
| 16 | `steamvr-hud-placement.png` | 手首、手、胴体、ヘッドセット、ワールド、不透明度、Grab panel の配置メニュー。 | マニュアル |
| 17 | `extension-popup.png` | バージョンと `Connected · Live tab ready` を表示する拡張機能ポップアップ。 | アーキテクチャガイド |
| 18 | `event-bus-status.png` | ブラウザで表示した `http://127.0.0.1:17845/api/status` の JSON（トークンは伏せる）。 | アドオンガイド |
| 19 | `release-assets.png` | ポータブル ZIP、ソースアーカイブ、チェックサムを含む GitHub Release ページ。 | リリースガイド |
| 20 | `architecture-diagram.png` | 動画/読み取り/書き込みプレーンのクリーンな図（`1600x900`）。 | アーキテクチャガイド |

## 3. 任意のスクリーンショット

| ファイル名 | 内容 |
| :--- | :--- |
| `theme-celestial.png` | `Celestial` ライトデザインパックのメインウィンドウ。 |
| `theme-oled.png` | `OLED` デザインパックのメインウィンドウ。 |
| `offline-simulator.png` | チャット、ギフト、フォロー、目標を発火するシミュレータータブ。 |
| `song-queue.png` | Now Playing、Skip、Ban、音量を含む楽曲キュー。 |
| `tts-settings.png` | Edge AI アドオン付き `TTS と音声モデル` 設定。 |
| `mod-log.png` | ローカル監査ログを表示する `ミュート / BAN 済み` パネル。 |

## 4. GitHub ソーシャルプレビュー

**`1280x640`** の `social-preview.png` を作成します:

- 左: TTL ADVANCE のワードマーク。
- 右: `hero-main-window.png` の切り抜き。
- 下部: `MIT · Rust · OBS-ready · Low RAM`。
- **Repository → Settings → General → Social preview** でアップロードします。

## 5. 翻訳版

各言語 README 用に、UI 言語を切り替えた後、少なくともヒーローとチャットを撮影します:

| 言語 | ファイル |
| :--- | :--- |
| Español (MX) | `hero-main-window.es-MX.png`, `chat-moderation.es-MX.png` |
| 日本語 | `hero-main-window.ja.png`, `chat-moderation.ja.png` |
| 简体中文 | `hero-main-window.zh-CN.png`, `chat-moderation.zh-CN.png` |

## 6. 公開前の最終確認

公開前に、どのキャプチャにも個人情報、トークン、実際の視聴者名が残っていないことを確認してください。
