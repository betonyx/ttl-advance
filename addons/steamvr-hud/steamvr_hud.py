"""TTL ADVANCE — Standalone SteamVR HUD Addon (IVROverlay, MIT).

Works completely independently of OVR Toolkit!
Install dependencies once:
    pip install openvr pillow websockets

Run while SteamVR + TTL ADVANCE are open:
    python addons/steamvr-hud/steamvr_hud.py --attach left --rows 5

Layout:
  - Top bar: Clock • OBS Status • Viewers | Coins | Likes | Follows
  - Left column: Live TikTok Chat (left color stripe matching main chat, Name @handle, message below)
  - Right column: Music Queue (simple Now Playing + upcoming queue: Title & Artist only)
  - Height automatically scales to `rows` messages/songs (live-synced from Preferences!)
  - Bottom interactive buttons: PLAY/PAUSE, NEXT SONG, MUTE TTS, WRIST (LEFT/RIGHT/HMD), OBS MIC MUTE
"""

from __future__ import annotations

import argparse
from functools import lru_cache
from pathlib import Path
import asyncio
from collections import deque
from datetime import datetime
import json
import os
import sys
import threading
import time
import urllib.request

try:
    from PIL import Image, ImageDraw, ImageFont
    import websockets
except ImportError as err:
    print(f"Missing dependency ({err}). Install with: pip install openvr pillow websockets")
    sys.exit(2)

API_BASE = os.environ.get("TTL_API_BASE", "http://127.0.0.1:17845")
WS_URL = API_BASE.replace("http://", "ws://") + "/ws/events"
WIDTH = 980
CARD_H = 68
CARD_GAP = 8
HEADER_H = 74
FOOTER_H = 92

state = {
    "chat": deque(maxlen=16),
    "followers": set(),
    "tiktok_handle": "",
    "obs_live": False,
    "obs_time": "00:00:00",
    "mic_muted": None,
    "obs_connected": None,
    "last_status": 0.0,
    "mic_pending": None,
    "feedback": "",
    "feedback_until": 0.0,
    "theme": {},
    "language": "en-US",
    "hover": None,
    "pressed": None,
    "effective_attach": None,
    "viewers": 0,
    "coins": 0,
    "likes": 0,
    "follows": 0,
    "now_playing": None,
    "queue": [],
    "playing": False,
    "rows": 5,
    "text_size": 22,
    "attach": "left",
    "attach_dirty": False,
    "colors": {
        "non_follower": "#ef4444",
        "follower": "#38bdf8",
        "moderator": "#a855f7",
        "streamer": "#0ea5e9",
        "fanclub": "#f97316",
        "gift": "#facc15",
        "follow": "#22c55e",
    },
}


def hex_to_rgba(hex_str: str) -> tuple[int, int, int, int]:
    s = str(hex_str or "").strip().lstrip("#")
    if len(s) == 6:
        try:
            return (int(s[0:2], 16), int(s[2:4], 16), int(s[4:6], 16), 255)
        except ValueError:
            pass
    return (37, 244, 238, 255)


@lru_cache(maxsize=24)
def load_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = (
        [r"C:\Windows\Fonts\segoeuib.ttf", r"C:\Windows\Fonts\arialbd.ttf"]
        if bold
        else [r"C:\Windows\Fonts\segoeui.ttf", r"C:\Windows\Fonts\arial.ttf"]
    )
    for path in candidates:
        if os.path.exists(path):
            try:
                return ImageFont.truetype(path, size)
            except Exception:
                pass
    return ImageFont.load_default()


FONT_HDR = load_font(22, bold=True)
FONT_STAT = load_font(18)
FONT_TEXT = load_font(22)
FONT_SUB = load_font(19)
FONT_BTN = load_font(20, bold=True)


@lru_cache(maxsize=24)
def cjk_font(locale, size):
    families = {"ja-JP": "meiryo.ttc", "zh-CN": "msyh.ttc", "zh-TW": "msjh.ttc"}
    for file in (families.get(locale), "msyh.ttc", "meiryo.ttc", "msjh.ttc", "YuGothR.ttc"):
        if file:
            try:
                return ImageFont.truetype(str(Path(r"C:\Windows\Fonts") / file), size)
            except OSError:
                continue
    return load_font(size)


def line(draw, x, center, width, value, font, color):
    text = " ".join(str(value).split())[:512]
    if any("\u3000" <= c <= "\u9fff" or "\uff00" <= c <= "\uffef" for c in text):
        locale = "ja-JP" if any("\u3040" <= c <= "\u30ff" for c in text) else state["language"]
        font = cjk_font(locale, font.size)
    if draw.textlength(text, font=font) > width:
        low, high = 0, len(text)
        while low < high:
            mid = (low + high + 1) // 2
            if draw.textlength(text[:mid] + "…", font=font) <= width:
                low = mid
            else:
                high = mid - 1
        text = text[:low] + "…"
    # Align the visible glyph bounds to the row center, including mixed-script lines.
    left, top, _, bottom = draw.textbbox((0, 0), text, font=font)
    draw.text((x - left, center - (top + bottom) // 2), text, fill=color, font=font)


def load_symbols():
    root = Path(__file__).resolve().parents[2] / "overlays"
    try:
        names = json.loads((root / "symbols.json").read_text(encoding="utf-8"))
        raw = (root / "symbols.alpha").read_bytes()
        size = 48 * 48
        return {name: Image.frombytes("L", (48, 48), raw[i*size:(i+1)*size]).resize(
            (28, 28), Image.Resampling.LANCZOS) for i, name in enumerate(names)}
    except (OSError, ValueError):
        return {}


SYMBOLS = load_symbols()


def feedback(message):
    state["feedback"] = message
    state["feedback_until"] = time.monotonic() + 3


def current_height() -> int:
    rows = max(2, min(12, int(state["rows"])))
    body_h = rows * (CARD_H + CARD_GAP) + 38
    return HEADER_H + body_h + FOOTER_H


def post_json(path: str) -> None:
    req = urllib.request.Request(
        f"{API_BASE}{path}",
        method="POST",
        data=b"{}",
        headers={"Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(req, timeout=2) as response:
            if not json.load(response).get("ok"):
                raise ValueError("Command rejected")
        if path.endswith("tts-abort"):
            feedback("Stop speech sent")
    except (OSError, ValueError):
        if path.endswith("obs-mic-mute"):
            state["mic_pending"] = None
        feedback("Command failed · retry")


def fetch_status_loop() -> None:
    while True:
        try:
            with urllib.request.urlopen(f"{API_BASE}/api/status", timeout=2) as r:
                d = json.loads(r.read().decode("utf-8"))
                obs = d.get("obs") or {}
                state["obs_live"] = bool(obs.get("streaming"))
                state["obs_time"] = str(obs.get("stream_timecode") or "00:00:00")
                state["obs_connected"] = bool(obs.get("connected"))
                state["mic_muted"] = obs.get("mic_muted") if obs.get("mic_known") and state["obs_connected"] else None
                state["last_status"] = time.monotonic()
                pending = state["mic_pending"]
                if pending and state["mic_muted"] is pending[0]:
                    state["mic_pending"] = None
            with urllib.request.urlopen(f"{API_BASE}/api/state", timeout=2) as r:
                s = json.loads(r.read().decode("utf-8"))
                state["theme"] = s.get("theme") or {}
                state["roles"] = s.get("roles") or {}
                state["language"] = s.get("language") or "en-US"
                stats = s.get("stats") or {}
                state["viewers"] = int(stats.get("viewers") or 0)
                state["coins"] = int(stats.get("coins") or 0)
                state["likes"] = int(stats.get("likes") or 0)
                state["follows"] = int(stats.get("follows") or 0)
                m = s.get("music") or {}
                state["playing"] = bool(m.get("playing"))
                state["now_playing"] = m.get("now_playing")
                state["queue"] = list(m.get("queue") or [])
                if s.get("chat_colors"):
                    state["colors"].update(s["chat_colors"])
                if s.get("tiktok_handle"):
                    state["tiktok_handle"] = str(s["tiktok_handle"]).lstrip("@").lower()
                vr = s.get("vr_hud") or {}
                state["text_size"] = max(18, min(26, int(vr.get("text_size", 22))))
                if vr.get("rows"):
                    state["rows"] = max(2, min(12, int(vr["rows"])))
        except Exception:
            pass
        time.sleep(1.2)


async def ws_listener() -> None:
    while True:
        try:
            async with websockets.connect(WS_URL) as ws:
                async for raw in ws:
                    msg = json.loads(raw)
                    ev = msg.get("event")
                    if ev == "chat":
                        c = msg["data"]
                        u = str(c.get("username") or "")
                        nick = str(c.get("nickname") or u)
                        ul = u.lower()
                        if state["tiktok_handle"] and ul == state["tiktok_handle"]:
                            kind = "streamer"
                        elif c.get("is_moderator"):
                            kind = "moderator"
                        elif ul in state["followers"]:
                            kind = "follower"
                        else:
                            kind = "non_follower"
                        state["chat"].append((kind, nick, f"@{u}", str(c.get("text") or "")))
                    elif ev == "gift":
                        g = msg["data"]
                        u = str(g.get("username") or "")
                        nick = str(g.get("nickname") or u)
                        state["chat"].append(("gift", nick, f"@{u}", f"sent {g.get('repeat_count', 1)}x {g.get('gift_name', 'Gift')}"))
                    elif ev == "follow":
                        f = msg["data"]
                        u = str(f.get("username") or "")
                        nick = str(f.get("nickname") or u)
                        state["followers"].add(u.lower())
                        state["chat"].append(("follow", nick, f"@{u}", "followed you!"))
                    elif ev == "subscribe":
                        s = msg["data"]
                        u = str(s.get("username") or "")
                        nick = str(s.get("nickname") or u)
                        state["chat"].append(("fanclub", nick, f"@{u}", "subscribed!"))
        except Exception:
            await asyncio.sleep(2)


def button_bounds(index, height):
    left = 12 + index * 194
    return left, height - FOOTER_H + 12, min(left + 182, WIDTH - 12), height - 14


def hit_test(px, py, height):
    for index in range(5):
        x1, y1, x2, y2 = button_bounds(index, height)
        if x1 <= px <= x2 and y1 <= py <= y2:
            return index
    return None


def compact(value):
    for divisor, suffix in [(10**9, "B"), (10**6, "M"), (1000, "K")]:
        if value >= divisor:
            return f"{value / divisor:.1f}{suffix}"
    return str(value)


def fresh():
    return time.monotonic() - state["last_status"] < 4


def render_hud_image() -> Image.Image:
    rows = max(2, min(12, int(state["rows"])))
    height = current_height()
    body_font = load_font(state["text_size"])
    title_font = load_font(state["text_size"], bold=True)
    theme = state["theme"]
    dark = theme.get("dark", True)
    bg = tuple(theme.get("bg", (20, 21, 28)))
    panel = tuple(theme.get("panel", (27, 29, 38)))
    widget = tuple(theme.get("widget", (36, 39, 52)))
    text = tuple(theme.get("text", (236, 240, 248)))
    border = tuple(theme.get("border", (48, 53, 70)))
    roles = state.get("roles", {})
    focus = tuple(roles.get("focus", (37, 244, 238) if dark else (14, 116, 144)))
    muted = tuple(roles.get("muted", (176, 185, 206) if dark else (71, 85, 105)))
    ready = tuple(roles.get("ready", (70, 210, 120) if dark else (22, 101, 52)))
    primary = tuple(roles.get("primary", (190, 18, 60)))
    img = Image.new("RGBA", (WIDTH, height), bg + (248,))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle((2, 2, WIDTH-3, height-3), 18, outline=border, width=2)
    now = time.monotonic()
    pending = state["mic_pending"]
    if pending and now > pending[1]:
        state["mic_pending"] = None
        feedback("Mic change unconfirmed")
    if not fresh():
        badge = "OBS unknown"
    elif not state["obs_connected"]:
        badge = "OBS offline"
    elif state["obs_live"]:
        badge = "LIVE " + state["obs_time"].split(".")[0]
    else:
        badge = "OBS ready"
    draw.rounded_rectangle((12, 12, WIDTH-12, 62), 12, fill=panel)
    line(draw, 24, 37, 195, datetime.now().strftime("TTL · %H:%M:%S"), FONT_HDR, focus)
    line(draw, 232, 37, 202, badge, FONT_HDR, ready if fresh() and state["obs_connected"] else muted)
    stats = "  ·  ".join(f"{compact(state[k])} {k}" for k in ("viewers", "coins", "likes", "follows"))
    line(draw, 448, 37, 508, state["feedback"] if now < state["feedback_until"] else stats, FONT_STAT, text)

    for x, heading in [(12, "CHAT"), (496, "MUSIC")]:
        draw.rounded_rectangle((x, HEADER_H, x+472, height-FOOTER_H), 12, fill=panel, outline=border)
        line(draw, x+14, HEADER_H+17, 440, heading, FONT_STAT, muted)

    def card(x, row, title, subtitle, stripe=None, active=False):
        y = HEADER_H + 34 + row * (CARD_H + CARD_GAP)
        draw.rounded_rectangle((x+10, y, x+462, y+CARD_H), 9, fill=widget,
                               outline=focus if active else border, width=2)
        if stripe:
            draw.rounded_rectangle((x+12, y+6, x+17, y+CARD_H-6), 2, fill=stripe)
        line(draw, x+26, y+19, 422, title, title_font, focus if active else text)
        line(draw, x+26, y+48, 422, subtitle, body_font if stripe else FONT_SUB, text)

    chat = list(state["chat"])[-rows:]
    if not chat:
        line(draw, 36, HEADER_H+66, 420, "Waiting for live chat…", FONT_TEXT, muted)
    for row, (kind, nick, handle, message) in enumerate(chat):
        stripe = hex_to_rgba(state["colors"].get(kind, "#ef4444"))
        badge = {"moderator": "MOD · ", "streamer": "HOST · ", "follower": "FOLLOW · "}.get(kind, "")
        card(12, row, f"{badge}{nick}  {handle}", message, stripe)
    current = state["now_playing"]
    if current:
        card(496, 0, current.get("title") or "", current.get("artist") or "", active=True)
    else:
        line(draw, 520, HEADER_H+66, 420, "No song playing", FONT_TEXT, muted)
    for row, song in enumerate(state["queue"][:rows-1], 1):
        card(496, row, f"{row}. {song.get('title') or ''}", song.get("artist") or "")

    mic = state["mic_muted"] if fresh() else None
    mic_label = "Mic unknown" if mic is None else ("Mic muted" if mic else "Mic on")
    if fresh() and not state["obs_connected"]:
        mic_label = "Unavailable"
    if state["mic_pending"]:
        mic_label = "Changing…"
    location = state["effective_attach"] or state["attach"]
    buttons = [
        ("pause", "Pause") if state["playing"] else ("play", "Play"),
        ("next", "Next track"), ("speech", "Stop speech"),
        ("vr", {"left": "Left wrist", "right": "Right wrist", "hmd": "Anchor: Head"}[location]),
        ("muted" if mic else "mic", mic_label),
    ]
    for index, (symbol, label) in enumerate(buttons):
        bounds = button_bounds(index, height)
        x, y, right, bottom = bounds
        center = (y + bottom) // 2
        color = (255, 255, 255) if index == 2 else text
        outline = ready if index == 4 and mic is False else border
        if state["hover"] == index:
            outline = focus
        if state["pressed"] == index:
            outline = text
        draw.rounded_rectangle(bounds, 10, fill=primary if index == 2 else widget,
                               outline=outline, width=4 if state["pressed"] == index else 2)
        mask = SYMBOLS.get(symbol)
        if mask is not None:
            img.paste(color, (x+9, center-14, x+37, center+14), mask)
        line(draw, x+43, center, right-x-49, label, FONT_BTN, color)
    return img


def handle_click(px: float, py: float, height: int) -> None:
    index = hit_test(px, py, height)
    if index is None:
        return
    if index == 3:
        order = ["left", "right", "hmd"]
        state["attach"] = order[(order.index(state["attach"]) + 1) % len(order)]
        state["attach_dirty"] = True
        return
    if index == 4:
        if state["mic_pending"] or not fresh() or state["mic_muted"] is None:
            feedback("Check OBS microphone")
            return
        state["mic_pending"] = (not state["mic_muted"], time.monotonic() + 4)
    path = {0: "/api/music/play-pause", 1: "/api/music/next",
            2: "/api/control/tts-abort", 4: "/api/control/obs-mic-mute"}[index]
    threading.Thread(target=post_json, args=(path,), daemon=True).start()


def apply_attachment(openvr_mod, overlay, handle) -> None:
    mode = state["attach"]
    t = openvr_mod.HmdMatrix34_t()
    t.m[0][0] = 1.0
    t.m[1][1] = 1.0
    t.m[2][2] = 1.0
    if mode in ("left", "right"):
        role = (
            openvr_mod.TrackedControllerRole_LeftHand
            if mode == "left"
            else openvr_mod.TrackedControllerRole_RightHand
        )
        dev = openvr_mod.VRSystem().getTrackedDeviceIndexForControllerRole(role)
        if dev != openvr_mod.k_unTrackedDeviceIndexInvalid:
            t.m[0][3] = 0.0
            t.m[1][3] = 0.14
            t.m[2][3] = -0.08
            state["effective_attach"] = mode
            overlay.setOverlayWidthInMeters(handle, 0.30)
            overlay.setOverlayTransformTrackedDeviceRelative(handle, dev, t)
            return
    state["effective_attach"] = "hmd"
    t.m[0][3] = -0.32
    t.m[1][3] = -0.16
    t.m[2][3] = -0.88
    overlay.setOverlayWidthInMeters(handle, 0.50)
    overlay.setOverlayTransformTrackedDeviceRelative(handle, openvr_mod.k_unTrackedDeviceIndex_Hmd, t)


def main() -> None:
    parser = argparse.ArgumentParser(description="TTL ADVANCE Standalone SteamVR HUD")
    parser.add_argument("--attach", choices=["left", "right", "hmd"], default="left")
    parser.add_argument("--rows", type=int, default=5, help="Visible height in messages/songs (2..12)")
    parser.add_argument("--preview", action="store_true", help="Render vr_hud_preview.png without SteamVR")
    args = parser.parse_args()
    state["attach"] = args.attach
    state["rows"] = max(2, min(12, args.rows))

    if args.preview:
        img = render_hud_image()
        img.save("vr_hud_preview.png")
        print(f"Saved VR HUD preview ({img.width}x{img.height}, {state['rows']} rows) to vr_hud_preview.png")
        return

    threading.Thread(target=fetch_status_loop, daemon=True).start()
    threading.Thread(target=lambda: asyncio.run(ws_listener()), daemon=True).start()

    try:
        import openvr
    except ImportError as err:
        print(f"Missing openvr ({err}). Install with: pip install openvr pillow websockets")
        sys.exit(2)

    try:
        openvr.init(openvr.VRApplication_Overlay)
    except Exception as err:
        print(f"Could not connect to SteamVR ({err}). Make sure SteamVR is running first!")
        sys.exit(1)

    overlay = openvr.IVROverlay()
    handle = overlay.createOverlay("ttl.advance.vrhud", "TTL ADVANCE VR HUD")
    overlay.setOverlayInputMethod(handle, openvr.VROverlayInputMethod_Mouse)
    overlay.setOverlayFlag(handle, openvr.VROverlayFlags_SendVRTouchpadEvents, True)
    apply_attachment(openvr, overlay, handle)
    overlay.showOverlay(handle)

    print("TTL ADVANCE Standalone SteamVR HUD running (Ctrl+C to exit).")
    ev = openvr.VREvent_t()
    try:
        while True:
            if state["attach_dirty"]:
                state["attach_dirty"] = False
                apply_attachment(openvr, overlay, handle)
            img = render_hud_image()
            overlay.setOverlayRaw(handle, img.tobytes("raw", "RGBA"), img.width, img.height, 4)
            while overlay.pollNextOverlayEvent(handle, ev):
                if ev.eventType in (openvr.VREvent_MouseMove, openvr.VREvent_MouseButtonDown, openvr.VREvent_MouseButtonUp):
                    px = ev.data.mouse.x * img.width
                    py = (1.0 - ev.data.mouse.y) * img.height
                    state["hover"] = hit_test(px, py, img.height)
                    if ev.eventType == openvr.VREvent_MouseButtonDown:
                        state["pressed"] = state["hover"]
                    elif ev.eventType == openvr.VREvent_MouseButtonUp:
                        if state["pressed"] == state["hover"]:
                            handle_click(px, py, img.height)
                        state["pressed"] = None
            time.sleep(0.06 if state["hover"] is not None else 0.15)
    except KeyboardInterrupt:
        pass
    finally:
        overlay.destroyOverlay(handle)
        openvr.shutdown()


if __name__ == "__main__":
    main()
