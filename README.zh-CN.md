# TTL ADVANCE

[English](README.md) · [Español (México)](README.es-MX.md) · [日本語](README.ja.md) · **简体中文**

一款轻量、模块化、采用 **MIT 许可证** 的 **OBS Studio** TikTok Live 助手，使用 **Rust**（`egui` + `egui_dock` + `tokio`）构建。

TTL ADVANCE 将视频编码和场景保留在 OBS 内（通过 Restream.io 或你的官方推流），同时为你提供一个超轻量（约 25–40 MB 内存）的可停靠桌面工作区，用于实时聊天、一键审核、OBS 控制，以及面向 Overlay、通用 OSC 和插件的开放本地 Event Bus。

![TTL ADVANCE 主窗口](docs/screenshots/hero-main-window.png)

---

## 主要功能（阶段 1 — 核心 MVP）

- **可停靠原生 UI（`egui` + `egui_dock`）：** 无需嵌入浏览器的开销，即可拖拽、拆分和重排面板。
- **账号安全解耦架构：**
  - **读取平面（方案 A）：** 严格只读的 `TikTokLive` Python 桥接（零 Cookie）。如果浏览器标签页关闭或崩溃，所有只读功能仍可不间断运行。
  - **写入平面（方案 B）：** 一个低内存的 `www.tiktok.com/@<handle>/live` 标签页，配合我们的 MV3 浏览器桥接扩展（`extension/`），拦截视频流（`.flv`/`.m3u8`/`.ts`/`.mp4`）、礼物动画（`.svga`/`.lottie`）和头像，在保持浏览器内存最低的同时，让 TikTok 自己的 JS 安全处理认证和签名。
- **审核与安全控制：**
  - 点击任意聊天消息 → 一键 **禁言（`Silenciar - LIVE completo`）** 或 **拉黑（`Bloquear`）**。
  - 审核员聊天命令：`@user !mute [reason]` 或 `!mute @user [reason]`（可选 `!ban` — **默认禁用**，可在设置中切换）。
  - 禁言/拉黑时可选的聊天公告（主播和审核员可分别切换）。
  - 硬性最小写入冷却（`>= 2000 ms`，默认 `3500 ms`）、优先队列（审核操作优先于聊天发送），以及连续错误或检测到 CAPTCHA 时自动暂停发送写入的 **Circuit Breaker**。
  - 被禁言/拉黑用户的本地 `mod_log.json` 审计日志，便于手动撤销参考。
- **OBS Studio 集成（`obs-websocket` v5）：** 实时 FPS/码率/时间码遥测、开始/停止直播和场景切换。
- **离线事件模拟器：** 无需开播即可安全测试聊天、审核员命令、礼物、关注和目标达成警报。
- **本地 Event Bus 与 VR 就绪控制 API（`127.0.0.1:17845`）：** 实时 WebSocket 流（`/ws/events`）、状态端点（`/api/status`）、停止直播（`/api/control/stop-stream`）和即时 **PANIC MUTE TTS**（`/api/control/tts-abort`）。

---

## 快速开始

### 前置要求
- **Rust** 工具链（`1.85+`，Edition 2024）
- **Python 3.10+** 与 `TikTokLive`：
  ```powershell
  pip install "TikTokLive>=7.0.0"
  ```
- **Chromium / Brave / Chrome**（仅在使用低内存浏览器桥接进行发送聊天/审核时需要）
- **OBS Studio 28+**，启用 `obs-websocket` v5（`Tools → WebSocket Server Settings`）

### 构建与运行
```powershell
git clone https://github.com/betonyx/ttl-advance.git
cd "TTL ADVANCE"
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release
```

### 加载低内存浏览器桥接扩展
1. 打开 `brave://extensions`（或 `chrome://extensions`），启用 **开发者模式**。
2. 点击 **加载已解压的扩展程序**，选择 `extension/` 文件夹。
3. 在 **TTL ADVANCE → 设置** 中输入你的 TikTok `@handle`：
   - 点击 **连接聊天** 开始只读聊天/礼物/观众采集。
   - 点击 **打开低内存直播标签页（方案 B）** 打开直播标签页，自动配对临时令牌，拦截视频播放器并启用 `桥接就绪`。

---

## 截图

| 停靠聊天 | 开播控制 |
| :---: | :---: |
| ![聊天面板](docs/screenshots/chat-moderation.png) | ![开播控制](docs/screenshots/start-live-panel.png) |

| Overlay Studio | 偏好设置 |
| :---: | :---: |
| ![Overlay Studio 编辑器](docs/screenshots/overlay-studio-editor.png) | ![常规偏好设置](docs/screenshots/preferences-general.png) |

| Celestial（浅色）主题 | OLED（纯黑）主题 |
| :---: | :---: |
| ![Celestial 主题](docs/screenshots/theme-celestial.png) | ![OLED 主题](docs/screenshots/theme-oled.png) |

更多截图与拍摄规范：[截图清单](docs/SCREENSHOTS.md)。

---

## 文档

所有指南均提供 **英语**、**西班牙语（墨西哥）**、**日语** 和 **简体中文**。请从 [文档中心](docs/zh-CN/README.md) 开始。

- [用户手册（主题、语言、Spotify、TTS、Buddies、SteamVR）](docs/zh-CN/USER_MANUAL.md)
- [架构与安全模型](docs/zh-CN/ARCHITECTURE.md)
- [本地 Overlay Studio 与 OBS 场景指南](docs/zh-CN/OVERLAY_STUDIO.md)
- [通用 OSC 路由器指南](docs/zh-CN/OSC_GUIDE.md)
- [插件协议 v1 与 Event Bus](docs/zh-CN/ADDON_PROTOCOL.md)
- [发布与打包指南](docs/zh-CN/RELEASE_PACKAGING.md)
- [贡献指南](CONTRIBUTING.md)

---

## 路线图

- [x] **阶段 1 与 1.25：** 核心 MVP（可停靠 `egui` UI、只读 `TikTokLive` 桥接、低内存 MV3 写入桥接、审核与安全控制、OBS WS v5、本地 Event Bus）
- [x] **阶段 1.5：** 核心 GitHub 文档
- [x] **阶段 2：** 通用 OSC 路由器（VRChat 预设 + 自动恢复脉冲）、本地 Web Overlay Studio（每个预设一个统一的 `1080×1920` OBS 链接、AlertBox 变化与动画、GIF/音频直接上传、8 向缩放、图层拖拽、Illustrator 风格吸附参考线）、多目标（进度条、环形 %、2D 物理礼物罐）、标签、排行榜（Top 1–10）
- [x] **阶段 2.5：** OSC 与 Overlay Studio 文档
- [x] **阶段 3：** OBS 风格桌面 UI（`File`/`View`/`Panels`/`Help`、偏好设置弹窗、配置保存/加载/重命名、设计包 `Onyx`/`Celestial`/`OLED` + 插件主题、5 种语言、彩色条纹聊天、`Start Live` 停靠面板）、Spotify Premium 点歌（活跃观众检查 + 点歌横幅）、Live Buddies（GIF/WebP + 礼物进化等级）、OBS 音频 TTS（即时硬终止恐慌静音 + Edge AI 语音插件）、独立 SteamVR（`IVROverlay`）插件
- [x] **阶段 3.5：** 完整发布文档与打包指南

---

## 许可证

基于 [MIT 许可证](LICENSE) 授权。
