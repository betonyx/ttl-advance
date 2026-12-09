# 架构与安全模型

[English](../en/ARCHITECTURE.md) · [Español (México)](../es-MX/ARCHITECTURE.md) · [日本語](../ja/ARCHITECTURE.md) · **简体中文**

TTL ADVANCE 将 **视频**、**读取采集** 和 **写入发送** 分离到严格隔离的平面中，因此某一个平面的故障绝不会拖垮其他平面，你的主 TikTok 账号也能保持安全。

```
视频平面（100% 官方）
  OBS Studio ──RTMP──▶ Restream.io / 官方推流 ──▶ TikTok Live

读取平面（方案 A — 零 Cookie，零账号风险）
  TikTok Live ──▶ scripts/tiktok_bridge.py (TikTokLive) ──NDJSON──▶ src/tiktok_ingest.rs
                                                                            │
写入平面（方案 B — 低内存已认证标签页）                                     ▼
  www.tiktok.com/@user/live（MV3 扩展，已拦截视频） ◀──ws── src/browser_bridge.rs
                                                                            ▲
核心运行时（Rust + Tokio + egui_dock）                                       │
  ├── src/moderation.rs  （优先队列、>=2 秒冷却、Circuit Breaker、mod_log.json）
  ├── src/obs.rs         （obs-websocket v5：1 Hz 遥测、开始/停止、场景）
  ├── src/event_bus.rs   （127.0.0.1:17845 — /ws/events、/api/status、/api/control/*）
  └── src/ui.rs          （原生可停靠 UI + 离线模拟器）
```

---

## 1. 读取平面（`src/tiktok_ingest.rs` + `scripts/tiktok_bridge.py`）

- 严格 **只读**：从不读取或附加 TikTok 的 `sessionid` Cookie。
- 作为受监管的子进程运行（`kill_on_drop(true)`），通过 `stdout` 上的 UTF-8 NDJSON 通信。
- 使用 600 条 `msg_id` 环形缓冲区去重，并在 TikTok 返回 `DEVICE_BLOCKED` 时应用指数退避（`30s..120s`）。
- 如果浏览器标签页（写入平面）关闭或崩溃，读取平面、OBS 遥测、Overlay 以及未来的 OSC/游戏插件仍会不间断运行。

---

## 2. 写入平面（`src/browser_bridge.rs` + `extension/`）

- 严格绑定到 `127.0.0.1:17846/bridge`。
- 使用常量时间比较的临时 256 位十六进制令牌认证连接；最多允许 **1 个活动客户端**。
- **自动配对：** 点击 **打开直播标签页（方案 B）** 会打开 `https://www.tiktok.com/@<handle>/live#ttl_port=...&ttl_token=...`。`extension/content.js` 读取 hash，立即通过 `history.replaceState` 从地址栏移除，并与本地服务器配对。
- **低内存拦截（`extension/rules.json`）：** MV3 `declarativeNetRequest` 规则拦截 `.flv`/`.m3u8`/`.ts`/`.mp4` 视频流、`pull-flv`/`pull-hls`/`pull-cmaf` 推流 URL、`.svga`/`.lottie` 礼物动画和头像（`avt`），在保留 TikTok 官方聊天/审核脚本的同时大幅降低浏览器内存。
- **已验证的 DOM 选择器（`extension/content.js`）：**
  - 聊天行：`[data-e2e="chat-message"]`
  - 主播账号：`[data-e2e="message-owner-name"]`
  - 操作菜单触发器：`[data-e2e="more-action-button"]`
  - 浮动弹层项：`[data-floating-ui-portal] [role="dialog"] .tux-menu-item` 中匹配 `Silenciar`/`Mute`（禁言整个 LIVE）和 `Bloquear`/`Block`（拉黑）的项。
- **重连 Circuit Breaker（`extension/background.js`）：** 连续 6 次失败后停止重连，避免关闭应用后的会话不断请求 localhost。

---

## 3. 审核与主账号安全（`src/moderation.rs`）

- **优先队列：** `Mute` 和 `Ban` 操作始终排在可选的 `SendChat` 公告之前。
- **硬性写入冷却：** 任意两次 TikTok 发送写入之间强制至少 `>= 2000 ms`（默认 `3500 ms`）。
- **Circuit Breaker：** 连续 3 次失败后自动打开，或在扩展检测到 CAPTCHA（`safety_blocked: true`）时立即打开。需要在 **已禁言 / 已拉黑** 面板中手动重置。
- **审核员权限（方案 B）：**
  - 受信任的审核员（TikTok mod 徽章或配置的允许列表）可以执行 `@user !mute [reason]` 或 `!mute @user [reason]`。
  - `@user !ban [reason]` **默认禁用**，必须在设置中显式启用。
- **审计日志：** 每次禁言/拉黑尝试都会写入 `mod_log.json`，便于手动撤销时参考。

---

## 4. 混合音频与 Overlay 策略

- 所有视觉 Overlay（阶段 2+）和 TTS 音频（阶段 3）都在 **OBS 浏览器源** 中运行，由 `ws://127.0.0.1:17845/ws/events` 提供数据——无需虚拟音频线，完全由 OBS 混音器控制。
- 点击 **PANIC MUTE TTS**（或 `POST /api/control/tts-abort`）会立即广播 `{"event":"tts_abort"}`，让 TTS 浏览器源在词中途中止当前播放（`<10 ms`）。
