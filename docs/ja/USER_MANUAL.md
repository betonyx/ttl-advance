# TTL ADVANCE — ユーザーマニュアル

[English](../en/USER_MANUAL.md) · [Español (México)](../es-MX/USER_MANUAL.md) · **日本語** · [简体中文](../zh-CN/USER_MANUAL.md)

![TTL ADVANCE メインウィンドウ](../screenshots/hero-main-window.png)

## 1. メインウィンドウとメニューバー

TTL ADVANCE は **OBS Studio** 風のドッキング可能なデスクトップレイアウト（約 25〜40 MB の RAM）を採用しています。

- **`ファイル`**
  - **設定…** — 2 列の設定モーダルを開きます（`一般とプロフィール`、`デザインパックと言語`、`チャット横の色`、`OBS Studio`、`Spotify Premium`、`モデレーション`、`アドオン`、およびアドオンごとのタブ）。
  - **オーバーレイスタジオを開く** — ブラウザで `http://127.0.0.1:17845/editor` を開きます（配信中は閉じれば追加 RAM は 0 MB）。
  - **プロフィールを保存 / プロフィールを読み込み / 名前を付けて保存…** — `./profiles/<name>.toml` に保存される名前付き設定プロフィールを管理します。
- **`表示`** — 下部の **OBS ステータスバー**（`LIVE/OFFLINE | Kbps | FPS | シーン`）を表示/非表示にするか、**レイアウトをリセット**します。
- **`パネル`** — 任意のドッキングパネル（`チャット`、`楽曲リクエスト`、`配信コントロール`、`OSC と VR`、`モデレーション`、`ログ`）を表示/非表示にします。
- **`ヘルプ`** — GitHub、Ko-fi、バージョン情報へのリンク。

---

## 2. デザインパックと言語（`ファイル → 設定 → デザインパックと言語`）

![デザインパックと言語設定](../screenshots/preferences-design-packs.png)

- **内蔵デザインパック:**
  - **Onyx（既定）:** 洗練されたダーク UI（`#14151c` / `#fe2c55`）。
  - **Celestial（ホワイト）:** 視認性の高いライト UI。
  - **OLED（純黒）:** OLED モニター向けの真の `#000000` 背景。
- **アドオンのデザインパック:** `addons/<your-pack>/theme.toml` に `theme.toml` を置き、**アドオンテーマを再読み込み**をクリックします:
  ```toml
  id = "cyber-mint"
  name = "Cyber Mint"
  dark = true
  bg = [12, 16, 20]
  panel = [18, 24, 30]
  widget = [26, 34, 44]
  border = [44, 58, 72]
  text = [235, 248, 245]
  accent = [37, 244, 238]
  ```
- **対応言語:** `English (US)`、`Español (México)`、`日本語`、`简体中文`、`繁體中文`。

---

## 3. チャット、モデレーション、`配信コントロール` パネル

| チャット | 配信コントロール |
| :---: | :---: |
| ![チャットとモデレーション](../screenshots/chat-moderation.png) | ![配信コントロールと音声](../screenshots/start-live-panel.png) |

- **チャットパネル:**
  - 上部バーにライブの **コイン · 視聴者 · いいね · フォロー**、**TTS: ON/OFF**、**TTS をスキップ / ミュート** を表示します。
  - 各行にはカスタマイズ可能な **4 px の左側カラーストライプ**（`設定 → チャット横の色`）があり、非フォロワー、フォロワー、`[MOD]`、`[ME]` 配信者、ファンクラブ/サブスク、ギフト、フォローを色分けします。本文は読みやすく保たれます。
  - コメントにはインラインの **ミュート**（`Silenciar - LIVE completo`）と **ブロック**（`Bloquear`）ボタンがあります。
  - 下部の **メッセージを入力** 欄はスクロール中も固定され、ローカルコマンド `@user !mute [reason]` / `@user !ban [reason]` を受け付けます。
- **`配信コントロール` パネル:**
  - **チャットに接続 / チャットを切断** — 読み取り専用の TikTok 取り込みを開始/停止します（`オプション A`）。
  - **Live タブを開く** — 低メモリ MV3 拡張機能を自動ペアリングして `www.tiktok.com/@<handle>/live` を開きます。準備完了で緑色の **`ブリッジ準備完了`** になります（`オプション B`）。
  - **リクエスト受付中 / リクエスト停止中** — `!sr` リクエストを開閉し、OBS の **楽曲リクエストバナー** を自動更新します。
  - **TTS: ON/OFF** — OBS オーディオ TTS を有効/無効にします。
  - **オーバーレイ音量 / TTS 音量** — 即時ミュートボタン付きのクイックスライダー。

![モデレーションとアカウント安全設定](../screenshots/preferences-moderation.png)

---

## 4. Spotify Premium 楽曲リクエスト（アクティブ視聴者チェック）

![Spotify Premium と楽曲リクエスト設定](../screenshots/preferences-spotify.png)

1. Spotify Developer Dashboard でアプリを作成し、リダイレクト URI を次に設定します:
   ```text
   http://127.0.0.1:17845/api/spotify/callback
   ```
2. **`ファイル → 設定 → Spotify Premium`** で **Client ID** と **Client Secret** を貼り付け、**保存** をクリックしてから **Spotify OAuth に接続** をクリックします。
3. **アクティブ視聴者と「Still Watching」保護:**
   - 視聴者は `!sr <song>` が受け付けられる前に、`Min Activity` ポイント（チャット、いいね、ギフト、フォロー）を貯める必要があります。
   - 次の曲に進むとき、TTL ADVANCE はリクエストした人が `Still Watching (min)`（既定 `10 分`）以内にアクティブだったかを確認し、非アクティブなリクエストを自動的にスキップします。

---

## 5. OBS オーディオ TTS と任意の AI ニューラルボイスアドオン

- **内蔵 TTS（追加 RAM 0 MB）:** OBS の統合 Browser Source（`overlays/scene.html`）内でネイティブ音声合成を使って再生します。仮想オーディオケーブルは不要です。
- **`<10 ms` のハードキル・パニックミュート:** **TTS をスキップ / ミュート**（チャットヘッダー）、**ミュート**（`配信コントロール`）、**PANIC MUTE TTS**（SteamVR HUD）をクリックすると、発話の途中でも即座にキャンセルされ、キューが空になります。
- **任意の AI ニューラルボイスアドオン（`addons/ai-tts-edge/`）:**
  ```powershell
  pip install edge-tts websockets
  python addons/ai-tts-edge/ai_tts.py
  ```
  チャットの `!ai <text>` を監視し、ニューラル MP3 を生成して（ローカル GPU 不要）ローカルにアップロードし、OBS 経由でクリーンに再生します。

---

## 6. Live Buddies（GIF / WebP とギフト進化ティア）

オーバーレイスタジオ（`http://127.0.0.1:17845/editor`）で **Live Buddies** ウィジェットを追加します:
- 既定のアニメーション GIF/WebP または PNG スプライトをアップロードします。
- **ギフト進化ティア**（`Min Coins`、`GIF/Sprite`、`Font`、`Name Color`）を追加すると、配信中に視聴者がギフトを送るほどバディが自動進化します。
- チャットコマンド: `!jump`、`!dance`。アイドル状態のバディは `Stay (s)` 後に自動で消えます。

---

## 7. 単体 SteamVR HUD アドオン（OVR Toolkit 不要）

### 単体 HUD の使い方

![VR HUD 設定](../screenshots/preferences-vr-hud.png)

**設定 → VR HUD** で既定のアタッチメント、不透明度、物理サイズ、テキストサイズ、行数を設定します。**OSC と VR → Launch standalone HUD** を選ぶと SteamVR で直接開きます。OpenVR の `IVROverlay` API を使用します。

必要に応じて Python 依存関係を一度インストールしてください。プロジェクトフォルダから HUD を起動することもできます:

```powershell
python -m pip install openvr pillow websockets glfw PyOpenGL
python addons/steamvr-hud/steamvr_hud.py
```

パネルにはライブチャット、ローカル時計、OBS 配信状態、楽曲リクエストキューが表示されます。ボタンで Spotify の再生と音量、音声停止、OBS マイクのミュート、パネルのアタッチメント変更ができます。

### パネルの配置と操作

- **Place** は左右の手首、左右の手、胴体、ヘッドセット、ワールドを切り替えます。胴体配置はヘッドセットのトラッキングから体の位置を推定するため、トラッカーは不要です。このメニューにはセッション限りの不透明度調整もあり、既定値は設定で保存されます。
- パネルを正確な位置に固定するには、SteamVR ダッシュボードを閉じた状態で **Grab panel** を使います。ボタンに照準を合わせ、トリガーを押したままコントローラーを動かし、離します。パネルは現在の HUD セッション中その位置に固定されます。
- コントローラーのポインターはパネル表面に沿って動きます。同じボタン上でトリガーを押して離すと作動します。手首または手モードでは反対側のコントローラーを使用します。
- HUD は VRChat をダッシュボード入力モードにしません。ダッシュボードを閉じている間も VRChat はトリガーを受け取れます。
