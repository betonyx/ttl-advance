# GitHub 截图清单

[English](../SCREENSHOTS.md) · [Español (México)](../es-MX/SCREENSHOTS.md) · [日本語](../ja/SCREENSHOTS.md) · **简体中文**

用此清单拍摄能提升 GitHub 首页和发布说明可用性的图片。最终文件保存在 `docs/screenshots/`。

## 0. 已包含的截图

以下文件已保存在 `docs/screenshots/`，并已链接到 README 和用户手册：

`hero-main-window.png`、`chat-moderation.png`、`start-live-panel.png`、`overlay-studio-editor.png`、`preferences-general.png`、`preferences-design-packs.png`、`preferences-spotify.png`、`preferences-moderation.png`、`preferences-vr-hud.png`、`theme-celestial.png`、`theme-oled.png`。

## 1. 拍摄规则

- **格式：** PNG、sRGB，UI 截图不要透明背景。
- **桌面应用：** Windows 显示缩放设为 `100%`，以 `1920x1080`（或 `2560x1440`）拍摄。
- **Overlay Studio：** 浏览器至少 `1600x1000`，确保 9:16 画布清晰可读。
- **隐私：** 隐藏或替换真实 `@handle`、观众名、头像、令牌、OBS 密码和 Spotify 客户端密钥。使用内置 **模拟器** 和演示名称。
- **一致性：** 主图集使用 **Onyx** 设计包，如空间允许再补一张 `Celestial` 和一张 `OLED` 变体。
- **体积：** 每个文件控制在 `2 MB` 以内，使用 `pngquant` 或 `oxipng` 优化。
- **命名：** `feature-name.png`；翻译 UI 使用 `feature-name.zh-CN.png` 等区域后缀。

## 2. 必需截图

| # | 文件名 | 内容 | 使用位置 |
| :---: | :--- | :--- | :--- |
| 1 | `hero-main-window.png` | 完整应用，停靠 `聊天` + `点歌请求` + `开播控制` + `OSC 与 VR`，OBS 状态栏在线。 | README 首图 |
| 2 | `chat-moderation.png` | 聊天特写：4 px 色条、`[MOD]`/`[ME]` 徽章、禁言/拉黑按钮、固定输入框。 | 功能网格 |
| 3 | `start-live-panel.png` | `开播控制` 面板：`桥接就绪`、TTS、音量、点歌状态。 | 功能网格 |
| 4 | `preferences-general.png` | `文件 → 设置 → 常规与配置`，含账号、语言、配置。 | 用户手册 |
| 5 | `preferences-design-packs.png` | 设计包和聊天侧边色条编辑器。 | 用户手册 |
| 6 | `preferences-spotify.png` | Spotify OAuth 字段、观众点歌规则、禁播歌曲。 | 用户手册 |
| 7 | `preferences-moderation.png` | 受信审核员、写入冷却、公告。 | 用户手册 |
| 8 | `preferences-vr-hud.png` | VR HUD 文字大小、行数、不透明度、物理尺寸、附着位置。 | 用户手册 |
| 9 | `overlay-studio-editor.png` | 三栏 Overlay Studio，含 9:16 画布、图层、检查器。 | README / Overlay 指南 |
| 10 | `overlay-alertbox.png` | AlertBox 检查器：事件开关、媒体上传、动画、变化。 | Overlay 指南 |
| 11 | `overlay-goals.png` | 进度条、环形 % 和 2D 物理礼物罐目标。 | Overlay 指南 |
| 12 | `overlay-leaderboards-buddies.png` | Top 1–10 排行榜和带进化等级的 Live Buddies。 | Overlay 指南 |
| 13 | `obs-scene.png` | OBS 场景使用一个指向 `/overlay?preset=...` 的 `1080x1920` 浏览器源。 | 快速开始 |
| 14 | `osc-router.png` | 已加载 VRChat 预设并启用规则的 OSC 面板。 | OSC 指南 |
| 15 | `steamvr-hud.png` | VR 视图中的 SteamVR HUD：聊天、时钟、OBS 状态、歌曲控制。 | README / 用户手册 |
| 16 | `steamvr-hud-placement.png` | 放置菜单：手腕、手、躯干、头显、世界、不透明度、Grab panel。 | 用户手册 |
| 17 | `extension-popup.png` | 扩展弹窗，显示版本和 `Connected · Live tab ready`。 | 架构指南 |
| 18 | `event-bus-status.png` | 浏览器中的 `http://127.0.0.1:17845/api/status` JSON（隐藏令牌）。 | 插件指南 |
| 19 | `release-assets.png` | GitHub Release 页面，含便携 ZIP、源码包、校验和。 | 发布指南 |
| 20 | `architecture-diagram.png` | 视频/读取/写入平面的清晰示意图（`1600x900`）。 | 架构指南 |

## 3. 可选截图

| 文件名 | 内容 |
| :--- | :--- |
| `theme-celestial.png` | 使用 `Celestial` 浅色设计包的主窗口。 |
| `theme-oled.png` | 使用 `OLED` 设计包的主窗口。 |
| `offline-simulator.png` | 模拟器标签页触发聊天、礼物、关注和目标。 |
| `song-queue.png` | 点歌队列，含正在播放、跳过、拉黑、音量。 |
| `tts-settings.png` | 含 Edge AI 插件的 `TTS 与语音模型` 设置。 |
| `mod-log.png` | `已禁言 / 已拉黑` 面板显示本地审计日志。 |

## 4. GitHub 社交预览图

创建一张 **`1280x640`** 的 `social-preview.png`：

- 左侧：TTL ADVANCE 字标。
- 右侧：裁剪的 `hero-main-window.png`。
- 底部文字：`MIT · Rust · OBS-ready · Low RAM`。
- 在 **Repository → Settings → General → Social preview** 上传。

## 5. 翻译版本

为每个语言 README，在切换 UI 语言后至少拍摄首图和聊天截图：

| 语言 | 文件 |
| :--- | :--- |
| Español (MX) | `hero-main-window.es-MX.png`, `chat-moderation.es-MX.png` |
| 日本語 | `hero-main-window.ja.png`, `chat-moderation.ja.png` |
| 简体中文 | `hero-main-window.zh-CN.png`, `chat-moderation.zh-CN.png` |

## 6. 发布前最终检查

发布前确认所有截图中都不含个人数据、令牌或真实观众名。
