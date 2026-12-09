# 通用 OSC 路由器指南

[English](../en/OSC_GUIDE.md) · [Español (México)](../es-MX/OSC_GUIDE.md) · [日本語](../ja/OSC_GUIDE.md) · **简体中文**

TTL ADVANCE 内置纯 Rust 的 UDP **OSC 1.0** 路由器（`src/osc.rs`），可将 TikTok Live 事件映射到任何支持 OSC 的应用或游戏，包括 **VRChat**、**Resonite**、**ChilloutVR**、**Unity/Godot**、**TouchDesigner** 和 **DAW**。

---

## 1. 快速设置（VRChat）

1. 在 **VRChat** 中打开 Action Menu → **Options → OSC → Enabled**。
2. 在 **TTL ADVANCE** 中打开 **OSC 与 VR** 标签页：
   - 勾选 **Enable OSC**（默认目标 `127.0.0.1:9000`）。
   - 点击 **Load VRChat Preset**（预配置 Gift Pulse、Gift Chatbox 和 Goal Celebration）。
   - 点击任意规则上的 **Test**，立即发送示例 UDP 数据包。
3. 在 **Settings** 标签页点击 **Save Settings**，将规则保存到 `ttl_advance.toml`。

---

## 2. 规则结构（`ttl_advance.toml`）

每条规则支持：

- **触发器：**
  - `gift`（`min_coins`）：当 `coins * repeat_count >= min_coins` 时触发
  - `follow`：任何新关注者时触发
  - `chat_command`（`command`）：当聊天消息以该命令开头时触发（例如 `!confetti`）
  - `goal_reached`：当当前直播目标达到 100% 时触发
- **值类型：** `bool`、`int`、`float` 或 `string`（支持 `{user}`、`{gift}`、`{coins}` 占位符）。
- **VRChat `/chatbox/input` 辅助：** 当 `address == "/chatbox/input"` 时，TTL ADVANCE 会自动编码 VRChat 签名 `,sTF`（`message`、`send_immediately = true`、`play_sfx = false`）。
- **自动恢复脉冲（`revert_after_ms`）：** 对于 `bool`、`int` 和 `float` 参数，设置 `revert_after_ms = 3000` 会在 3 秒后自动发送 `false` / `0` / `0.0`，且不会阻塞路由器。
- **速率限制（`min_interval_ms`）：** 防止连续礼物刷屏淹没目标 UDP 端口（默认 `250 ms`）。
