# ユニバーサル OSC ルーターガイド

[English](../en/OSC_GUIDE.md) · [Español (México)](../es-MX/OSC_GUIDE.md) · **日本語** · [简体中文](../zh-CN/OSC_GUIDE.md)

TTL ADVANCE には、TikTok Live のイベントを OSC 対応のあらゆるアプリやゲームへマッピングする、純粋な Rust 製の UDP **OSC 1.0** ルーター（`src/osc.rs`）が含まれています。**VRChat**、**Resonite**、**ChilloutVR**、**Unity/Godot**、**TouchDesigner**、**DAW** に対応します。

---

## 1. クイックセットアップ（VRChat）

1. **VRChat** で Action Menu → **Options → OSC → Enabled** を開きます。
2. **TTL ADVANCE** で **OSC と VR** タブを開きます:
   - **Enable OSC** をオンにします（既定の宛先は `127.0.0.1:9000`）。
   - **Load VRChat Preset** をクリックします（Gift Pulse、Gift Chatbox、Goal Celebration が事前設定されます）。
   - 任意のルールで **Test** をクリックすると、サンプル UDP パケットが即座に送信されます。
3. **Settings** タブで **Save Settings** をクリックし、ルールを `ttl_advance.toml` に保存します。

---

## 2. ルールの構成（`ttl_advance.toml`）

各ルールは次をサポートします:

- **トリガー:**
  - `gift` (`min_coins`): `coins * repeat_count >= min_coins` で発火
  - `follow`: 新規フォロワーで発火
  - `chat_command` (`command`): チャットメッセージがそのコマンドで始まると発火（例: `!confetti`）
  - `goal_reached`: アクティブな配信目標が 100% に達すると発火
- **値の型:** `bool`、`int`、`float`、`string`（`{user}`、`{gift}`、`{coins}` プレースホルダー対応）。
- **VRChat `/chatbox/input` ヘルパー:** `address == "/chatbox/input"` のとき、TTL ADVANCE は VRChat のシグネチャ `,sTF`（`message`、`send_immediately = true`、`play_sfx = false`）を自動的にエンコードします。
- **自動復帰パルス（`revert_after_ms`）:** `bool`、`int`、`float` パラメーターで `revert_after_ms = 3000` を設定すると、ルーターをブロックせずに 3 秒後に `false` / `0` / `0.0` を自動送信します。
- **レート制限（`min_interval_ms`）:** ギフトの連打が対象 UDP ポートを圧迫するのを防ぎます（既定 `250 ms`）。
