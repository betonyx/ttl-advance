# ローカルオーバーレイスタジオと統合 OBS シーンガイド

[English](../en/OVERLAY_STUDIO.md) · [Español (México)](../es-MX/OVERLAY_STUDIO.md) · **日本語** · [简体中文](../zh-CN/OVERLAY_STUDIO.md)

TTL ADVANCE はメインのデスクトップアプリを純粋なネイティブ Rust（`egui`、約 25〜40 MB の RAM）に保ちながら、`http://127.0.0.1:17845/editor` で **StreamElements 風の 9:16 オーバーレイスタジオ** をローカル配信します。

![オーバーレイスタジオのエディター](../screenshots/overlay-studio-editor.png)

> **配信中は追加 RAM 0 MB:** シーンの設計や調整をするときだけオーバーレイスタジオを開き、**Save Live** をクリックしてブラウザタブを閉じます。OBS は 1 つのローカル Browser Source URL から直接シーンをレンダリングします。

---

## 1. シーンプリセットごとに 1 つの OBS リンク

1. **TTL ADVANCE → OSC とオーバーレイ** で **オーバーレイスタジオを開く** をクリックします。
2. シーンプリセット（例: `INICIO`、`GAMING`）を選択または作成し、**Copy OBS Link** をクリックします:
   ```text
   http://127.0.0.1:17845/overlay?preset=INICIO
   ```
3. **OBS Studio** で、シーンごとに **1 つ** の Browser Source を追加します:
   - **URL:** `http://127.0.0.1:17845/overlay?preset=INICIO`
   - **幅:** `1080` · **高さ:** `1920`
   - **音声:** OBS ミキサーでネイティブに制御（仮想オーディオデバイス不要）。
4. スタジオで **Save Live** をクリックするたびに、OBS はレイアウトとスタイルを自動的にホットリロードします。

---

## 2. スタジオの機能

- **3 列レスポンシブレイアウト:** 左（**ドラッグで並べ替え可能なレイヤー**、**位置/サイズ/スタイル**、**タイポグラフィ**）、中央（**9:16 ライブプレビューキャンバス**、TikTok 上部バーとチャット/キャプションのセーフゾーン付き）、右（**専用設定と AlertBox インスペクター**）。
- **60 FPS の CPU に優しいキャンバス:** `setPointerCapture` + `requestAnimationFrame` + `transform: translate3d(...)` を使用し、ブラウザのハードウェアアクセラレーションを無効にしてもドラッグと **8 方向のリサイズ** が滑らかに動作します。
- **Illustrator 風スマートスナップガイド:** キャンバス中央 X/Y、セーフゾーン端、他のウィジェットの端/中央に吸着する整列ライン。
- **StreamElements 風 AlertBox:**
  - **Follower**、**Subscriber**、**Gift**、**Goal Reached** のイベントごとに個別のトグルと設定。
  - **メディアの直接アップロード:** GIF/PNG/WebP 画像と MP3/WAV/OGG 音声を PC から `./overlay_assets/` へ直接アップロード（1 ファイル最大 15 MB）。サムネイルと音声プレビュー付き。
  - **3 レイアウト:** `Overlap`、`Row`、`Column`。
  - **アニメーション設定:** 入退場アニメーション一式（`Fade`、`Slide`、`Zoom`、`Bounce`、`Flip`、`Rotate`、`Roll`、`LightSpeed`）、再生時間、テキスト入場アニメーションの分離、`Show Text After` 遅延。
  - **ティア別・ランダムバリエーション:** `amount >= X`、`amount == X`、`Chance %` でカスタム GIF/音声/メッセージを発火。
- **搭載ウィジェット:** `AlertBox`、複数の独立した **Stream Goals**（**プログレスバー**、**円形 %**、目標・種類・任意の `Auto Level-Up` を持つ **2D 物理ギフトジャー**）、**Leaderboards**（`Gifts`、`Likes`、`Watch Time`、`Mixed` の **Top 1〜10**）、**Music Queue**（Now Playing + 次の 2 曲）、**楽曲リクエスト状態バナー**（`配信コントロール` のトグルで OPEN/CLOSED テキストを自動切替）、**Live Buddies**（GIF/WebP スプライト + **ギフト進化ティア** + `!jump`/`!dance`）、**Labels**（`Latest Follower`、`Total Followers`、`Latest Gifter`、`Top Gifter`）、**Static / Custom HTML & CSS**。
- **キャンバス内 1:1 エミュレーション:** **Emulate** を `Preview live on OBS` オフで使うと、配信に発火せずエディター内で実際のアニメーションをプレビューできます。オンにすると OBS でライブテストできます。
- **プリセットのバックアップと共有:** 上部バーの **Export** / **Import** で `.ttl-overlay.json` シーンプリセットを保存・共有できます。

---

## 3. キーボードショートカット

| ショートカット | 動作 |
| :--- | :--- |
| `矢印キー` | 選択ウィジェットを `1 px` 移動 |
| `Shift + 矢印キー` | 選択ウィジェットを `10 px` 移動 |
| `Ctrl + Z` / `Ctrl + Y` | 元に戻す / やり直す |
| `Ctrl + D` | 選択ウィジェットを複製 |
| `Delete` | 選択ウィジェットを削除 |
| `Ctrl + S` | 保存して OBS へライブ反映 |
