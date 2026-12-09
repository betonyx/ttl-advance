# TTL ADVANCE 文档

[English](../README.md) · [Español (México)](../es-MX/README.md) · [日本語](../ja/README.md) · **简体中文**

TTL ADVANCE 是一款轻量、模块化、采用 MIT 许可证的 OBS Studio TikTok Live 助手。文档按语言组织，方便独立维护和审阅。

---

## 1. 从这里开始

| 指南 | 内容 | 链接 |
| :--- | :--- | :---: |
| **用户手册** | 窗口布局、主题、语言、聊天与审核、Spotify、TTS、Live Buddies、SteamVR HUD | [阅读](USER_MANUAL.md) |
| **架构与安全模型** | 读取平面、写入平面、审核控制、本地 Event Bus | [阅读](ARCHITECTURE.md) |
| **Overlay Studio** | 9:16 画布、图层、AlertBox、目标、排行榜、OBS 链接 | [阅读](OVERLAY_STUDIO.md) |
| **OSC 指南** | UDP OSC 1.0 路由器、VRChat 预设、脉冲、速率限制 | [阅读](OSC_GUIDE.md) |
| **插件协议 v1** | WebSocket 事件、REST 控制 API、插件清单 | [阅读](ADDON_PROTOCOL.md) |
| **发布与打包** | 发布前检查、便携 ZIP 结构、Git 标签流程 | [阅读](RELEASE_PACKAGING.md) |
| **截图清单** | GitHub README 和发布页所需图片 | [阅读](SCREENSHOTS.md) |

> **权威来源：** 英文页面为准。功能变更时先更新英文，再同步到其他语言。

---

## 2. 仓库结构

```text
TTL ADVANCE/
├── src/                 # Rust 应用：UI、采集、审核、OBS、OSC、Event Bus、Spotify、TTS
├── scripts/             # 只读 TikTokLive Python 桥接 + 发布打包
├── extension/           # 低内存 MV3 浏览器桥接（视频拦截 + 写入）
├── overlays/            # 统一的 1080x1920 OBS 场景 + 本地 Overlay Studio
├── addons/              # SteamVR HUD 和可选 AI TTS 插件
└── docs/                # 本文档（en、es-MX、ja、zh-CN）
```

---

## 3. 翻译状态

| 页面 | English | Español (MX) | 日本語 | 简体中文 |
| :--- | :---: | :---: | :---: | :---: |
| README（GitHub 首页） | ✅ | ✅ | ✅ | ✅ |
| 用户手册 | ✅ | ✅ | ✅ | ✅ |
| 架构 | ✅ | ✅ | ✅ | ✅ |
| Overlay Studio | ✅ | ✅ | ✅ | ✅ |
| OSC 指南 | ✅ | ✅ | ✅ | ✅ |
| 插件协议 | ✅ | ✅ | ✅ | ✅ |
| 发布与打包 | ✅ | ✅ | ✅ | ✅ |

---

## 4. 参与文档贡献

1. 各语言的标题、表格和代码块结构保持一致。
2. 不要翻译字面标识符：文件路径、JSON 键、CLI 参数、`127.0.0.1:17845`、`ttl-advance.exe`。
3. 菜单和按钮使用 `src/i18n.rs` 中的官方 UI 标签。
4. 截图因语言而异；请使用区域后缀命名，例如 `chat-panel.zh-CN.png`。
5. 提交拉取请求前检查链接（参见 [SCREENSHOTS.md](SCREENSHOTS.md) 中的清单）。
