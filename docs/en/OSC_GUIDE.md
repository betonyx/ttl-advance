# Universal OSC Router Guide

TTL ADVANCE includes a pure-Rust UDP **OSC 1.0** router (`src/osc.rs`) that maps live TikTok events to any OSC-capable app or game—including **VRChat**, **Resonite**, **ChilloutVR**, **Unity/Godot**, **TouchDesigner**, and **DAWs**.

---

## 1. Quick Setup (VRChat)

1. In **VRChat**, open the Action Menu → **Options → OSC → Enabled**.
2. In **TTL ADVANCE**, open the **OSC & Overlays** tab:
   - Check **Enable OSC** (default destination `127.0.0.1:9000`).
   - Click **Load VRChat Preset** (pre-configures Gift Pulse, Gift Chatbox, and Goal Celebration).
   - Click **Test** on any rule to send a sample UDP packet immediately.
3. Click **Save Settings** in the **Settings** tab to persist your rules to `ttl_advance.toml`.

---

## 2. Rule Anatomy (`ttl_advance.toml`)

Each rule supports:
- **Triggers:**
  - `gift` (`min_coins`): fires when `coins * repeat_count >= min_coins`
  - `follow`: fires on any new follower
  - `chat_command` (`command`): fires when a chat message starts with that command (e.g. `!confetti`)
  - `goal_reached`: fires when the active stream goal hits 100%
- **Value Types:** `bool`, `int`, `float`, or `string` (supports `{user}`, `{gift}`, `{coins}` placeholders).
- **VRChat `/chatbox/input` Helper:** When `address == "/chatbox/input"`, TTL ADVANCE automatically encodes the VRChat signature `,sTF` (`message`, `send_immediately = true`, `play_sfx = false`).
- **Auto-Revert Pulses (`revert_after_ms`):** For `bool`, `int`, and `float` parameters, setting `revert_after_ms = 3000` automatically sends `false` / `0` / `0.0` after 3 seconds without blocking the router.
- **Rate Limiting (`min_interval_ms`):** Prevents rapid gift streaks from flooding the target UDP port (default `250 ms`).
