# Guía del router OSC universal

[English](../en/OSC_GUIDE.md) · **Español (México)** · [日本語](../ja/OSC_GUIDE.md) · [简体中文](../zh-CN/OSC_GUIDE.md)

TTL ADVANCE incluye un router **OSC 1.0** por UDP, escrito en Rust puro (`src/osc.rs`), que asigna los eventos de TikTok Live a cualquier app o juego compatible con OSC, incluyendo **VRChat**, **Resonite**, **ChilloutVR**, **Unity/Godot**, **TouchDesigner** y **DAWs**.

---

## 1. Configuración rápida (VRChat)

1. En **VRChat**, abre el Action Menu → **Options → OSC → Enabled**.
2. En **TTL ADVANCE**, abre la pestaña **OSC y VR**:
   - Marca **Enable OSC** (destino predeterminado `127.0.0.1:9000`).
   - Haz clic en **Load VRChat Preset** (preconfigura Gift Pulse, Gift Chatbox y Goal Celebration).
   - Haz clic en **Test** en cualquier regla para enviar un paquete UDP de muestra de inmediato.
3. Haz clic en **Save Settings** en la pestaña **Settings** para guardar tus reglas en `ttl_advance.toml`.

---

## 2. Anatomía de una regla (`ttl_advance.toml`)

Cada regla admite:

- **Disparadores:**
  - `gift` (`min_coins`): se activa cuando `coins * repeat_count >= min_coins`
  - `follow`: se activa con cualquier seguidor nuevo
  - `chat_command` (`command`): se activa cuando un mensaje de chat empieza con ese comando (por ejemplo, `!confetti`)
  - `goal_reached`: se activa cuando la meta activa del directo llega al 100 %
- **Tipos de valor:** `bool`, `int`, `float` o `string` (admite marcadores `{user}`, `{gift}`, `{coins}`).
- **Ayudante de `/chatbox/input` de VRChat:** cuando `address == "/chatbox/input"`, TTL ADVANCE codifica automáticamente la firma de VRChat `,sTF` (`message`, `send_immediately = true`, `play_sfx = false`).
- **Pulsos con reversión automática (`revert_after_ms`):** para parámetros `bool`, `int` y `float`, `revert_after_ms = 3000` envía automáticamente `false` / `0` / `0.0` después de 3 segundos sin bloquear el router.
- **Límite de velocidad (`min_interval_ms`):** evita que ráfagas de regalos saturen el puerto UDP de destino (predeterminado `250 ms`).
