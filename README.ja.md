# TTL ADVANCE

[English](README.md) · [Español (México)](README.es-MX.md) · **日本語** · [简体中文](README.zh-CN.md)

**OBS Studio** 向けの軽量でモジュール式の **MIT ライセンス** TikTok Live コンパニオン。**Rust**（`egui` + `egui_dock` + `tokio`）で構築されています。

TTL ADVANCE は動画エンコードとシーンを OBS 内（Restream.io または公式インジェスト）に保ちながら、ライブチャット、1 クリックモデレーション、OBS 制御、そしてオーバーレイ・ユニバーサル OSC・アドオン向けのオープンなローカル Event Bus を備えた、超軽量（約 25〜40 MB の RAM）のドッキング可能なデスクトップワークスペースを提供します。

![TTL ADVANCE メインウィンドウ](docs/screenshots/hero-main-window.png)

---

## 主な機能（フェーズ 1 — コア MVP）

- **ドッキング可能なネイティブ UI（`egui` + `egui_dock`）:** 埋め込みブラウザのオーバーヘッドなしで、パネルをドラッグ・分割・再配置できます。
- **アカウント安全な分離アーキテクチャ:**
  - **読み取りプレーン（オプション A）:** 厳密に読み取り専用の `TikTokLive` Python ブリッジ（Cookie なし）。ブラウザタブが閉じたりクラッシュしても、読み取り専用機能は中断なく動作し続けます。
  - **書き込みプレーン（オプション B）:** 低メモリの `www.tiktok.com/@<handle>/live` タブ 1 つと MV3 ブラウザブリッジ拡張機能（`extension/`）を組み合わせ、動画ストリーム（`.flv`/`.m3u8`/`.ts`/`.mp4`）、ギフトアニメーション（`.svga`/`.lottie`）、アバターをブロックしてブラウザ RAM を最小限に保ちながら、TikTok 自身の JS が認証と署名を安全に処理します。
- **モデレーションと安全制御:**
  - チャットメッセージをクリック → 1 クリックで **ミュート（`Silenciar - LIVE completo`）** または **ブロック（`Bloquear`）**。
  - モデレーター向けチャットコマンド: `@user !mute [reason]` または `!mute @user [reason]`（任意の `!ban` は **既定で無効**、設定で切り替え可能）。
  - ミュート/BAN 時の任意のチャットアナウンス（配信者とモデレーターで個別に切り替え可能）。
  - 書き込みのハード最小クールダウン（`>= 2000 ms`、既定 `3500 ms`）、優先キュー（モデレーションがチャット投稿より先）、連続エラーや CAPTCHA 検出時に送信書き込みを一時停止する自動 **Circuit Breaker**。
  - ミュート/BAN したユーザーのローカル `mod_log.json` 監査ログ（手動取り消しの参照用）。
- **OBS Studio 連携（`obs-websocket` v5）:** ライブの FPS/ビットレート/タイムコード テレメトリ、配信開始/停止、シーン切り替え。
- **オフラインイベントシミュレーター:** 配信せずにチャット、モデレーターコマンド、ギフト、フォロー、目標達成アラートを安全にテスト。
- **ローカル Event Bus と VR 対応制御 API（`127.0.0.1:17845`）:** リアルタイム WebSocket ストリーム（`/ws/events`）、ステータスエンドポイント（`/api/status`）、配信停止（`/api/control/stop-stream`）、即時 **PANIC MUTE TTS**（`/api/control/tts-abort`）。

---

## クイックスタート

### 前提条件
- **Rust** ツールチェーン（`1.85+`、Edition 2024）
- **Python 3.10+** と `TikTokLive`:
  ```powershell
  pip install "TikTokLive>=7.0.0"
  ```
- **Chromium / Brave / Chrome**（低メモリブラウザブリッジ経由の送信チャット/モデレーションを使う場合のみ）
- **OBS Studio 28+** と `obs-websocket` v5 有効化（`Tools → WebSocket Server Settings`）

### ビルドと実行
```powershell
git clone https://github.com/betonyx/ttl-advance.git
cd "TTL ADVANCE"
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release
```

### 低メモリブラウザブリッジ拡張機能の読み込み
1. `brave://extensions`（または `chrome://extensions`）を開き、**デベロッパーモード** を有効にします。
2. **パッケージ化されていない拡張機能を読み込む** をクリックし、`extension/` フォルダーを選択します。
3. **TTL ADVANCE → 設定** で TikTok の `@handle` を入力します:
   - **チャットに接続** をクリックして、読み取り専用のチャット/ギフト/視聴者取り込みを開始します。
   - **Live タブを開く（オプション B）** をクリックしてライブタブを開き、一時トークンを自動ペアリングし、動画プレーヤーをブロックして `ブリッジ準備完了` を有効にします。

---

## スクリーンショット

| ドッキングチャット | 配信コントロール |
| :---: | :---: |
| ![チャットパネル](docs/screenshots/chat-moderation.png) | ![配信コントロール](docs/screenshots/start-live-panel.png) |

| オーバーレイスタジオ | 設定 |
| :---: | :---: |
| ![オーバーレイスタジオ](docs/screenshots/overlay-studio-editor.png) | ![一般設定](docs/screenshots/preferences-general.png) |

| Celestial（ライト）テーマ | OLED（純黒）テーマ |
| :---: | :---: |
| ![Celestial テーマ](docs/screenshots/theme-celestial.png) | ![OLED テーマ](docs/screenshots/theme-oled.png) |

その他の画像と撮影ガイド: [スクリーンショット一覧](docs/SCREENSHOTS.md)。

---

## ドキュメント

すべてのガイドは **英語**、**スペイン語（メキシコ）**、**日本語**、**簡体字中国語** で利用できます。[ドキュメントハブ](docs/ja/README.md) から始めてください。

- [ユーザーマニュアル（テーマ、言語、Spotify、TTS、Buddies、SteamVR）](docs/ja/USER_MANUAL.md)
- [アーキテクチャと安全モデル](docs/ja/ARCHITECTURE.md)
- [ローカルオーバーレイスタジオと OBS シーンガイド](docs/ja/OVERLAY_STUDIO.md)
- [ユニバーサル OSC ルーターガイド](docs/ja/OSC_GUIDE.md)
- [アドオンプロトコル v1 と Event Bus](docs/ja/ADDON_PROTOCOL.md)
- [リリースとパッケージングガイド](docs/ja/RELEASE_PACKAGING.md)
- [コントリビューションガイド](CONTRIBUTING.md)

---

## ロードマップ

- [x] **フェーズ 1 と 1.25:** コア MVP（ドッキング `egui` UI、読み取り専用 `TikTokLive` ブリッジ、低メモリ MV3 書き込みブリッジ、モデレーションと安全制御、OBS WS v5、ローカル Event Bus）
- [x] **フェーズ 1.5:** コア GitHub ドキュメント
- [x] **フェーズ 2:** ユニバーサル OSC ルーター（VRChat プリセット + 自動復帰パルス）、ローカル Web オーバーレイスタジオ（プリセットごとに 1 つの統合 `1080×1920` OBS リンク、AlertBox バリエーションとアニメーション、GIF/音声の直接アップロード、8 方向リサイズ、レイヤードラッグ、Illustrator 風スナップガイド）、マルチ目標（バー、円形 %、2D 物理ギフトジャー）、ラベル、リーダーボード（Top 1〜10）
- [x] **フェーズ 2.5:** OSC とオーバーレイスタジオのドキュメント
- [x] **フェーズ 3:** OBS 風デスクトップ UI（`File`/`View`/`Panels`/`Help`、環境設定ポップアップ、プロフィールの保存/読み込み/名前変更、デザインパック `Onyx`/`Celestial`/`OLED` + アドオンテーマ、5 言語、カラーストライプチャット、`Start Live` ドック）、Spotify Premium 楽曲リクエスト（アクティブ視聴者チェック + 楽曲リクエストバナー）、Live Buddies（GIF/WebP + ギフト進化ティア）、OBS オーディオ TTS（即時ハードキル・パニックミュート + Edge AI ボイスアドオン）、単体 SteamVR（`IVROverlay`）アドオン
- [x] **フェーズ 3.5:** 完全なリリースドキュメントとパッケージングガイド

---

## ライセンス

[MIT ライセンス](LICENSE) の下でライセンスされています。
