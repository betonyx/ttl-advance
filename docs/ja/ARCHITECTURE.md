# アーキテクチャと安全モデル

[English](../en/ARCHITECTURE.md) · [Español (México)](../es-MX/ARCHITECTURE.md) · **日本語** · [简体中文](../zh-CN/ARCHITECTURE.md)

TTL ADVANCE は **動画**、**読み取り取り込み**、**書き込み送信** を厳密に分離されたプレーンに分割します。これにより、1 つの障害が他を停止させることはなく、メインの TikTok アカウントが保護されます。

```
動画プレーン（100% 公式）
  OBS Studio ──RTMP──▶ Restream.io / 公式インジェスト ──▶ TikTok Live

読み取りプレーン（オプション A — Cookie なし、アカウントリスクなし）
  TikTok Live ──▶ scripts/tiktok_bridge.py (TikTokLive) ──NDJSON──▶ src/tiktok_ingest.rs
                                                                            │
書き込みプレーン（オプション B — 低メモリ認証タブ）                        ▼
  www.tiktok.com/@user/live (MV3 拡張機能、動画ブロック) ◀──ws── src/browser_bridge.rs
                                                                            ▲
コアランタイム（Rust + Tokio + egui_dock）                                  │
  ├── src/moderation.rs  (優先キュー、>=2 秒クールダウン、Circuit Breaker、mod_log.json)
  ├── src/obs.rs         (obs-websocket v5: 1 Hz テレメトリ、開始/停止、シーン)
  ├── src/event_bus.rs   (127.0.0.1:17845 — /ws/events, /api/status, /api/control/*)
  └── src/ui.rs          (ネイティブドッキング UI + オフラインシミュレーター)
```

---

## 1. 読み取りプレーン（`src/tiktok_ingest.rs` + `scripts/tiktok_bridge.py`）

- 厳密に **読み取り専用**: TikTok の `sessionid` Cookie を読んだり添付したりしません。
- 監視対象の子プロセス（`kill_on_drop(true)`）として実行され、`stdout` 上の UTF-8 NDJSON で通信します。
- 600 件の `msg_id` リングバッファでイベントを重複排除し、TikTok が `DEVICE_BLOCKED` を返した場合は指数バックオフ（`30s..120s`）を適用します。
- ブラウザタブ（書き込みプレーン）が閉じたりクラッシュしても、読み取りプレーン、OBS テレメトリ、オーバーレイ、将来の OSC/ゲームアドオンは中断なく動作し続けます。

---

## 2. 書き込みプレーン（`src/browser_bridge.rs` + `extension/`）

- 厳密に `127.0.0.1:17846/bridge` にバインドします。
- 一時的な 256 ビットの 16 進トークンを定数時間比較で認証します。**アクティブなクライアントは 1 つ** のみ許可されます。
- **自動ペアリング:** **Live タブを開く（オプション B）** をクリックすると `https://www.tiktok.com/@<handle>/live#ttl_port=...&ttl_token=...` が開きます。`extension/content.js` がハッシュを読み取り、`history.replaceState` で即座にアドレスバーから削除し、ローカルサーバーとペアリングします。
- **低メモリブロック（`extension/rules.json`）:** MV3 `declarativeNetRequest` ルールが `.flv`/`.m3u8`/`.ts`/`.mp4` ストリーム、`pull-flv`/`pull-hls`/`pull-cmaf` インジェスト URL、`.svga`/`.lottie` ギフトアニメーション、アバター画像（`avt`）をブロックし、TikTok の公式チャット/モデレーションスクリプトを維持したままブラウザ RAM を大幅に削減します。
- **検証済み DOM セレクター（`extension/content.js`）:**
  - チャット行: `[data-e2e="chat-message"]`
  - オーナーハンドル: `[data-e2e="message-owner-name"]`
  - アクションメニューのトリガー: `[data-e2e="more-action-button"]`
  - フローティングポップオーバー項目: `[data-floating-ui-portal] [role="dialog"] .tux-menu-item` のうち `Silenciar`/`Mute`（LIVE 全体をミュート）と `Bloquear`/`Block`（BAN）に一致するもの。
- **再接続 Circuit Breaker（`extension/background.js`）:** 6 回失敗すると再接続を停止し、アプリを閉じたセッションが localhost を圧迫しないようにします。

---

## 3. モデレーションとメインアカウントの安全（`src/moderation.rs`）

- **優先キュー:** `Mute` と `Ban` は常に任意の `SendChat` アナウンスより先に処理されます。
- **書き込みハードクールダウン:** 2 つの送信書き込みの間に最低 `>= 2000 ms`（既定 `3500 ms`）の間隔を強制します。
- **Circuit Breaker:** 3 回連続失敗後、または拡張機能が CAPTCHA を検出した場合（`safety_blocked: true`）に直ちに Open になります。**ミュート / BAN 済み** パネルで手動リセットが必要です。
- **モデレーター権限（オプション B）:**
  - 信頼されたモデレーター（TikTok の mod バッジまたは設定済み許可リスト）は `@user !mute [reason]` または `!mute @user [reason]` を実行できます。
  - `@user !ban [reason]` は **既定で無効** で、設定で明示的に有効化する必要があります。
- **監査ログ:** すべてのミュート/BAN 試行は手動での取り消し参照用に `mod_log.json` へ保存されます。

---

## 4. ハイブリッド音声とオーバーレイ戦略

- すべてのビジュアルオーバーレイ（フェーズ 2 以降）と TTS 音声（フェーズ 3）は、`ws://127.0.0.1:17845/ws/events` から供給される **OBS Browser Source** 内で動作します。仮想オーディオケーブルは不要で、OBS ミキサーで完全に制御できます。
- **PANIC MUTE TTS**（または `POST /api/control/tts-abort`）をクリックすると `{"event":"tts_abort"}` が即座にブロードキャストされ、TTS Browser Source が発話途中で再生を中止します（`<10 ms`）。
