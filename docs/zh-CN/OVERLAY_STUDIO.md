# 本地 Overlay Studio 与统一 OBS 场景指南

[English](../en/OVERLAY_STUDIO.md) · [Español (México)](../es-MX/OVERLAY_STUDIO.md) · [日本語](../ja/OVERLAY_STUDIO.md) · **简体中文**

TTL ADVANCE 保持主桌面应用为纯原生 Rust（`egui`，约 25–40 MB 内存），同时在 `http://127.0.0.1:17845/editor` 本地提供完整的 **StreamElements 风格 9:16 Overlay Studio**。

![Overlay Studio 编辑器](../screenshots/overlay-studio-editor.png)

> **直播时 0 MB 额外内存：** 只在设计或调整场景时打开 Overlay Studio，点击 **Save Live** 后关闭浏览器标签页。OBS 会直接从单个本地浏览器源 URL 渲染你的场景。

---

## 1. 每个场景预设一个统一 OBS 链接

1. 在 **TTL ADVANCE → OSC 与 Overlay** 中点击 **打开 Overlay Studio**。
2. 选择或创建场景预设（例如 `INICIO`、`GAMING`），然后点击 **Copy OBS Link**：
   ```text
   http://127.0.0.1:17845/overlay?preset=INICIO
   ```
3. 在 **OBS Studio** 中，为每个场景添加 **一个** 浏览器源：
   - **URL：** `http://127.0.0.1:17845/overlay?preset=INICIO`
   - **宽度：** `1080` · **高度：** `1920`
   - **音频：** 在 OBS 混音器中原生控制（无需虚拟音频设备）。
4. 每次在 Studio 中点击 **Save Live**，OBS 都会自动热重载布局和样式。

---

## 2. Studio 功能

- **三栏响应式布局：** 左侧（**可拖拽重排图层**、**位置/尺寸/样式**、**排版**）、中间（**9:16 实时预览画布**，带 TikTok 顶部栏与聊天/字幕安全区）、右侧（**专用设置和 AlertBox 检查器**）。
- **60 FPS CPU 友好画布：** 使用 `setPointerCapture` + `requestAnimationFrame` + `transform: translate3d(...)`，即使关闭浏览器硬件加速，拖拽和 **8 向缩放** 也能保持流畅。
- **Illustrator 风格智能吸附参考线：** 吸附到画布中心 X/Y、安全区边缘和其他组件的边缘/中心。
- **StreamElements 风格 AlertBox：**
  - 针对 **Follower**、**Subscriber**、**Gift** 和 **Goal Reached** 的独立开关和逐事件设置。
  - **直接媒体上传：** 从电脑直接上传 GIF/PNG/WebP 图片和 MP3/WAV/OGG 音频到 `./overlay_assets/`（单文件最大 15 MB），带缩略图和音频试听。
  - **3 种布局：** `Overlap`、`Row`、`Column`。
  - **动画设置：** 完整的进入/退出动画套件（`Fade`、`Slide`、`Zoom`、`Bounce`、`Flip`、`Rotate`、`Roll`、`LightSpeed`）、时长、独立文本进入动画和 `Show Text After` 延迟。
  - **等级与随机变化：** 当 `amount >= X`、`amount == X` 或按 `Chance %` 触发自定义 GIF/音频/消息。
- **内置组件：** `AlertBox`、多个独立 **Stream Goals**（**进度条**、**环形 %**、带每个目标数值、类型和可选 `Auto Level-Up` 的 **2D 物理礼物罐**）、**Leaderboards**（`Gifts`、`Likes`、`Watch Time`、`Mixed` 的 **Top 1–10**）、**Music Queue**（正在播放 + 接下来 2 首）、**点歌状态横幅**（随 `开播控制` 开关自动切换开启/关闭文本）、**Live Buddies**（GIF/WebP 精灵 + **礼物进化等级** + `!jump`/`!dance`）、**Labels**（`Latest Follower`、`Total Followers`、`Latest Gifter`、`Top Gifter`）和 **Static / Custom HTML & CSS**。
- **画布内 1:1 模拟：** 取消勾选 `Preview live on OBS` 后使用 **Emulate**，可在编辑器中预览真实动画而不在直播中触发；勾选后可在 OBS 中实时测试。
- **预设备份与分享：** 使用顶部栏的 **Export** / **Import** 保存或分享 `.ttl-overlay.json` 场景预设。

---

## 3. 键盘快捷键

| 快捷键 | 操作 |
| :--- | :--- |
| `方向键` | 将选中组件移动 `1 px` |
| `Shift + 方向键` | 将选中组件移动 `10 px` |
| `Ctrl + Z` / `Ctrl + Y` | 撤销 / 重做 |
| `Ctrl + D` | 复制选中组件 |
| `Delete` | 删除选中组件 |
| `Ctrl + S` | 保存并实时推送到 OBS |
