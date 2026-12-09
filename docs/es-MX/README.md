# Documentación de TTL ADVANCE

[English](../README.md) · **Español (México)** · [日本語](../ja/README.md) · [简体中文](../zh-CN/README.md)

TTL ADVANCE es un acompañante ligero para TikTok Live en OBS Studio, con licencia MIT. La documentación está organizada por idioma para que cada página se pueda mantener y revisar por separado.

---

## 1. Empieza aquí

| Guía | Qué cubre | Enlace |
| :--- | :--- | :---: |
| **Manual de usuario** | Ventanas, temas, idiomas, chat y moderación, Spotify, TTS, Live Buddies, SteamVR HUD | [Leer](USER_MANUAL.md) |
| **Arquitectura y modelo de seguridad** | Plano de lectura, plano de escritura, controles de moderación, Event Bus local | [Leer](ARCHITECTURE.md) |
| **Overlay Studio** | Lienzo 9:16, capas, AlertBox, metas, leaderboards, enlace para OBS | [Leer](OVERLAY_STUDIO.md) |
| **Guía de OSC** | Router UDP OSC 1.0, preset de VRChat, pulsos y límites de velocidad | [Leer](OSC_GUIDE.md) |
| **Protocolo de addons v1** | Eventos por WebSocket, API REST de control, manifiestos de addons | [Leer](ADDON_PROTOCOL.md) |
| **Compilación y empaquetado** | Verificaciones previas, estructura del ZIP portátil, etiquetado en Git | [Leer](RELEASE_PACKAGING.md) |
| **Lista de capturas** | Imágenes necesarias para el README y las releases de GitHub | [Leer](SCREENSHOTS.md) |

> **Fuente canónica:** las páginas en inglés son la referencia. Cuando cambie una función, actualiza primero el inglés y luego replica el cambio en los demás idiomas.

---

## 2. Mapa del repositorio

```text
TTL ADVANCE/
├── src/                 # App en Rust: UI, ingest, moderación, OBS, OSC, event bus, Spotify, TTS
├── scripts/             # Puente Python TikTokLive de solo lectura + empaquetado
├── extension/           # Browser Bridge MV3 de bajo consumo (bloqueo de video + escritura)
├── overlays/            # Escena unificada 1080x1920 para OBS + Overlay Studio local
├── addons/              # SteamVR HUD y addon opcional de TTS con IA
└── docs/                # Esta documentación (en, es-MX, ja, zh-CN)
```

---

## 3. Estado de traducción

| Página | English | Español (MX) | 日本語 | 简体中文 |
| :--- | :---: | :---: | :---: | :---: |
| README (portada de GitHub) | ✅ | ✅ | ✅ | ✅ |
| Manual de usuario | ✅ | ✅ | ✅ | ✅ |
| Arquitectura | ✅ | ✅ | ✅ | ✅ |
| Overlay Studio | ✅ | ✅ | ✅ | ✅ |
| Guía de OSC | ✅ | ✅ | ✅ | ✅ |
| Protocolo de addons | ✅ | ✅ | ✅ | ✅ |
| Compilación y empaquetado | ✅ | ✅ | ✅ | ✅ |

---

## 4. Cómo contribuir a la documentación

1. Mantén la misma estructura de títulos, tablas y bloques de código en todos los idiomas.
2. No traduzcas identificadores literales: rutas de archivo, claves JSON, flags de CLI, `127.0.0.1:17845`, `ttl-advance.exe`.
3. Usa las etiquetas oficiales de la interfaz que aparecen en `src/i18n.rs`.
4. Las capturas son específicas de cada idioma; nómbralas con el sufijo de configuración regional, por ejemplo `chat-panel.es-MX.png`.
5. Revisa los enlaces antes de abrir un pull request (consulta la lista en [SCREENSHOTS.md](SCREENSHOTS.md)).
