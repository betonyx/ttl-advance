# TTL ADVANCE — 用户手册

[English](../en/USER_MANUAL.md) · [Español (México)](../es-MX/USER_MANUAL.md) · [日本語](../ja/USER_MANUAL.md) · **简体中文**

![TTL ADVANCE 主窗口](../screenshots/hero-main-window.png)

## 1. 主窗口与菜单栏

TTL ADVANCE 采用简洁、可停靠的 **OBS Studio 风格**桌面布局（约 25–40 MB 内存）：

- **`文件`**
  - **设置…** — 打开双栏设置弹窗（`常规与配置`、`设计包与语言`、`聊天侧边颜色`、`OBS Studio`、`Spotify Premium`、`审核`、`插件`，以及各插件标签页）。
  - **打开 Overlay Studio** — 在浏览器中打开 `http://127.0.0.1:17845/editor`（直播时关闭可节省 0 MB 额外内存）。
  - **保存配置 / 加载配置 / 另存为…** — 管理保存在 `./profiles/<name>.toml` 中的命名配置。
- **`视图`** — 显示或隐藏底部 **OBS 状态栏**（`LIVE/OFFLINE | Kbps | FPS | 场景`）或 **重置布局**。
- **`面板`** — 显示或隐藏任意可停靠面板（`聊天`、`点歌请求`、`开播控制`、`OSC 与 VR`、`审核`、`日志`）。
- **`帮助`** — GitHub、Ko-fi 和关于链接。

---

## 2. 设计包与语言（`文件 → 设置 → 设计包与语言`）

![设计包与语言设置](../screenshots/preferences-design-packs.png)

- **内置设计包：**
  - **Onyx（默认）：** 简洁深色 UI（`#14151c` / `#fe2c55`）。
  - **Celestial（白色）：** 高清晰度浅色 UI。
  - **OLED（纯黑）：** 真正的 `#000000` 背景，适合 OLED 显示器。
- **自定义插件设计包：** 将 `theme.toml` 放入 `addons/<your-pack>/theme.toml`，然后点击 **重新加载插件主题**：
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
- **支持语言：** `English (US)`、`Español (México)`、`日本語`、`简体中文`、`繁體中文`。

---

## 3. 聊天、审核与 `开播控制` 面板

| 聊天 | 开播控制 |
| :---: | :---: |
| ![聊天与审核](../screenshots/chat-moderation.png) | ![开播控制与音频](../screenshots/start-live-panel.png) |

- **聊天面板：**
  - 顶部栏实时显示 **金币 · 观众 · 点赞 · 关注**、**TTS: 开/关** 和 **跳过 / 静音 TTS**。
  - 每行都有可自定义的 **4 px 左侧色条**（在 `设置 → 聊天侧边颜色` 中配置），用于非粉丝、粉丝、`[MOD]`、`[ME]` 主播、粉丝团/订阅、礼物和关注，让消息文本保持干净易读。
  - 观众评论带有内联 **禁言**（`Silenciar - LIVE completo`）和 **拉黑**（`Bloquear`）按钮。
  - 底部 **输入消息** 框在滚动时保持固定，支持本地命令 `@user !mute [reason]` / `@user !ban [reason]`。
- **`开播控制` 面板：**
  - **连接聊天 / 断开聊天** — 启动或停止严格只读的 TikTok 采集（`方案 A`）。
  - **打开直播标签页** — 打开 `www.tiktok.com/@<handle>/live`，自动配对低内存 MV3 扩展；就绪后变绿显示 **`桥接就绪`**（`方案 B`）。
  - **点歌开启 / 点歌关闭** — 开启或关闭 `!sr` 请求，并自动更新 OBS 中的 **点歌横幅**。
  - **TTS: 开/关** — 启用或禁用 OBS 音频 TTS。
  - **Overlay 音量与 TTS 音量** — 带即时静音按钮的快捷滑块。

![审核与主账号安全设置](../screenshots/preferences-moderation.png)

---

## 4. Spotify Premium 点歌（活跃观众检查）

![Spotify Premium 与点歌规则](../screenshots/preferences-spotify.png)

1. 在 Spotify Developer Dashboard 创建应用，并将重定向 URI 设置为：
   ```text
   http://127.0.0.1:17845/api/spotify/callback
   ```
2. 在 **`文件 → 设置 → Spotify Premium`** 中粘贴 **Client ID** 和 **Client Secret**，点击 **保存**，然后点击 **连接 Spotify OAuth**。
3. **活跃观众与“仍在观看”保护：**
   - 观众必须先获得 `Min Activity` 点数（聊天、点赞、送礼物或关注），`!sr <song>` 才会被接受。
   - 切换到下一首歌时，TTL ADVANCE 会检查点歌者是否在 `Still Watching (min)`（默认 `10 分钟`）内活跃，并自动跳过不活跃的点歌者。

---

## 5. OBS 音频 TTS 与可选 AI 神经语音插件

- **内置 TTS（0 MB 额外内存）：** 使用原生语音合成，直接在你的统一 OBS 浏览器源（`overlays/scene.html`）中播放，无需虚拟音频线。
- **即时 `<10 ms` 硬终止恐慌静音：** 点击 **跳过 / 静音 TTS**（聊天顶部）、**静音**（`开播控制`）或 **PANIC MUTE TTS**（SteamVR HUD）会立即在词中途取消语音并清空队列。
- **可选 AI 神经语音插件（`addons/ai-tts-edge/`）：**
  ```powershell
  pip install edge-tts websockets
  python addons/ai-tts-edge/ai_tts.py
  ```
  监听聊天中的 `!ai <text>`，生成神经 MP3（无需本地 GPU），在本地上传，并通过 OBS 清晰播放。

---

## 6. Live Buddies（GIF / WebP 与礼物进化等级）

在 Overlay Studio（`http://127.0.0.1:17845/editor`）中添加 **Live Buddies** 组件：
- 上传默认动画 GIF/WebP 或 PNG 精灵图。
- 添加 **礼物进化等级**（`Min Coins`、`GIF/Sprite`、`Font`、`Name Color`），观众的伙伴会随着直播中的打赏自动进化。
- 聊天命令：`!jump`、`!dance`。空闲伙伴会在 `Stay (s)` 后自动消失。

---

## 7. 独立 SteamVR HUD 插件（无需 OVR Toolkit）

### 使用独立 HUD

![VR HUD 设置](../screenshots/preferences-vr-hud.png)

在 **设置 → VR HUD** 中设置默认附着位置、不透明度、物理尺寸、文字大小和行数。选择 **OSC 与 VR → Launch standalone HUD** 可直接在 SteamVR 中打开。它使用 OpenVR 的 `IVROverlay` API。

如需要，请先安装 Python 依赖。也可以从项目文件夹启动 HUD：

```powershell
python -m pip install openvr pillow websockets glfw PyOpenGL
python addons/steamvr-hud/steamvr_hud.py
```

面板显示实时聊天、本地时钟、OBS 直播状态和点歌队列。按钮可控制 Spotify 播放和音量、停止语音、静音 OBS 麦克风，以及切换面板附着位置。

### 放置与操作面板

- **Place** 在左右手腕、左右手、躯干、头显和世界之间切换。躯干放置通过头显追踪估算身体位置，不需要追踪器。此菜单还提供仅本次会话生效的不透明度控制；设置中保存默认值。
- 要将面板精确固定到想要的位置，请在 SteamVR 仪表盘关闭时使用 **Grab panel**。瞄准按钮，按住扳机，移动手柄，然后松开。面板会在当前 HUD 会话中固定在该位置。
- 手柄指针沿着面板表面移动。在同一按钮上按下并松开扳机即可激活。在手腕或手部模式下，使用另一只手柄。
- HUD 不会让 VRChat 进入仪表盘输入模式。仪表盘关闭时，VRChat 仍可接收扳机输入。
