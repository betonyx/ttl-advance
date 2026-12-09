"""TTL ADVANCE — Standalone SteamVR HUD Addon (IVROverlay, MIT).

Works completely independently of OVR Toolkit!
Install dependencies once:
    python -m pip install openvr pillow websockets glfw PyOpenGL

Run while SteamVR + TTL ADVANCE are open:
    python addons/steamvr-hud/steamvr_hud.py --attach left_hand --rows 5

Shows live chat, OBS status and the song-request queue. Aim at a button and
squeeze the trigger. Placement offers either hand, torso, headset,
and world space. Grab panel adjusts the selected attachment on release.
"""

from __future__ import annotations

import argparse
from functools import lru_cache
from pathlib import Path
import asyncio
from collections import deque
from datetime import datetime
import json
import math
import os
import sys
import threading
import time
import unicodedata
import urllib.request

try:
    from PIL import Image, ImageDraw, ImageFont, features
    import websockets
except ImportError as err:
    print(f"Missing dependency ({err}). Install with: python -m pip install openvr pillow websockets glfw PyOpenGL")
    sys.exit(2)

API_BASE = os.environ.get("TTL_API_BASE", "http://127.0.0.1:17845")
WS_URL = API_BASE.replace("http://", "ws://") + "/ws/events"
WIDTH = 980
CARD_H = 68
CARD_GAP = 8
HEADER_H = 74
FOOTER_H = 152
BODY_INSET = 78
ATTACH_LABELS = {
    "left_hand": "Left hand", "right_hand": "Right hand", "torso": "Torso",
    "hmd": "Headset", "world": "World",
}
ATTACHMENTS = tuple(ATTACH_LABELS)
LEGACY_ANCHORS = {
    "left": "left_hand", "left_inner": "left_hand",
    "right": "right_hand", "right_inner": "right_hand",
}
DEVICE_ANCHORS = {
    "left_hand": ("left", (0.0, 0.10, -0.12), 0.39),
    "right_hand": ("right", (0.0, 0.10, -0.12), 0.39),
    "hmd": ("hmd", (-0.24, -0.15, -0.91), 0.49),
}
TRIGGER_PRESS = 0.65
TRIGGER_RELEASE = 0.40
RELEASE_MARGIN = 10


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
    "cursor": None,
    "ws_connected": False,
    "ws_error": "",
    "effective_attach": None,
    "viewers": 0,
    "coins": 0,
    "likes": 0,
    "follows": 0,
    "music": {},
    "music_updated": 0.0,
    "music_pending": False,
    "queue_page": 0,
    "rows": 5,
    "text_size": 22,
    "attach": "left_hand",
    "placement_menu": False,
    "dashboard": False,
    "grabbing": False,
    "opacity": 96,
    "scale": 100,
    "desktop_opacity": None,
    "desktop_scale": None,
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
HAS_TEXT_SHAPING = features.check_feature("raqm")


@lru_cache(maxsize=96)
def windows_font(file, size):
    try:
        return ImageFont.truetype(str(Path(r"C:\Windows\Fonts") / file), size)
    except OSError:
        return None


@lru_cache(maxsize=4096)
def has_glyph(font, char):
    return bytes(font.getmask(char)) != bytes(font.getmask("\U0010ffff"))


def text_clusters(text):
    cluster = ""
    for char in text:
        code = ord(char)
        if cluster and (
            unicodedata.category(char).startswith("M")
            or char == "\u200d" or cluster.endswith("\u200d")
            or 0x1F3FB <= code <= 0x1F3FF
            or (0x1F1E6 <= code <= 0x1F1FF and len(cluster) == 1
                and 0x1F1E6 <= ord(cluster) <= 0x1F1FF)
        ):
            cluster += char
        else:
            if cluster:
                yield cluster
            cluster = char
    if cluster:
        yield cluster


def text_font(cluster, font):
    char = cluster[0]
    emoji = "\ufe0f" in cluster or 0x1F000 <= ord(char) <= 0x1FAFF
    if not emoji and (char.isascii() or has_glyph(font, char)):
        return font, False
    language = state["language"]
    regional = {"ja-JP": "meiryo.ttc", "zh-CN": "msyh.ttc", "zh-TW": "msjh.ttc"}
    candidates = [
        regional.get(language), "msyh.ttc", "msjh.ttc", "meiryo.ttc", "YuGothR.ttc",
        "malgun.ttf", "Nirmala.ttc", "LeelawUI.ttf", "javatext.ttf",
        "seguisym.ttf", "cambria.ttc", "ARIALUNI.TTF",
    ]
    if emoji:
        candidates.insert(0, "seguiemj.ttf")
    else:
        candidates.append("seguiemj.ttf")
    for file in candidates:
        if file and (fallback := windows_font(file, getattr(font, "size", 22))) and has_glyph(fallback, char):
            return fallback, file == "seguiemj.ttf"
    return font, False


def line(draw, x, center, width, value, font, color):
    text = " ".join(str(value).split())[:512]
    runs = []
    for cluster in text_clusters(text):
        face, colored = text_font(cluster, font)
        if colored and not HAS_TEXT_SHAPING and len(cluster) > 1:
            # Basic FreeType draws skin tones as separate swatches unless shaping is available.
            cluster = "".join(char for char in cluster if not 0x1F3FB <= ord(char) <= 0x1F3FF)
        if runs and runs[-1][0] is face:
            runs[-1][2] += cluster
        else:
            runs.append([face, colored, cluster])

    # Keep a single baseline for mixed scripts and clip at a complete text cluster.
    remaining = width
    visible = []
    for face, colored, text in runs:
        advance = draw.textlength(text, font=face)
        if advance <= remaining:
            visible.append([face, colored, text, advance])
            remaining -= advance
            continue
        ellipsis_width = draw.textlength("…", font=font)
        fit = ""
        for cluster in text_clusters(text):
            if draw.textlength(fit + cluster, font=face) + ellipsis_width > remaining:
                break
            fit += cluster
        if fit:
            advance = draw.textlength(fit, font=face)
            visible.append([face, colored, fit, advance])
            remaining -= advance
        while remaining < ellipsis_width and visible:
            prior_face, prior_color, prior, prior_width = visible.pop()
            remaining += prior_width
            clusters = list(text_clusters(prior))
            while clusters and draw.textlength("".join(clusters), font=prior_face) + ellipsis_width > remaining:
                clusters.pop()
            if clusters:
                prior = "".join(clusters)
                prior_width = draw.textlength(prior, font=prior_face)
                visible.append([prior_face, prior_color, prior, prior_width])
                remaining -= prior_width
                break
        if remaining >= ellipsis_width:
            visible.append([font, False, "…", ellipsis_width])
        break
    if not visible:
        return
    ink = [draw.textbbox((0, 0), text, font=face, anchor="ls", embedded_color=colored)
           for face, colored, text, _ in visible]
    baseline = center - (min(box[1] for box in ink) + max(box[3] for box in ink)) // 2
    for face, colored, text, advance in visible:
        draw.text((x, baseline), text, font=face, anchor="ls", fill=color, embedded_color=colored)
        x += advance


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
    body_h = rows * (CARD_H + CARD_GAP) + BODY_INSET
    return HEADER_H + body_h + FOOTER_H


def post_json(path: str, payload: dict | None = None) -> None:
    music = path.startswith("/api/music/")
    req = urllib.request.Request(
        f"{API_BASE}{path}",
        method="POST",
        data=json.dumps(payload or {}).encode("utf-8"),
        headers={"Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(req, timeout=33 if music else 2) as response:
            result = json.load(response)
            if not result.get("ok"):
                raise ValueError(result.get("error") or "Command rejected")
        if path.endswith("tts-abort"):
            feedback("Stop speech sent")
        elif music:
            feedback("Spotify accepted the command")
    except (OSError, ValueError) as err:
        if path.endswith("obs-mic-mute"):
            state["mic_pending"] = None
        feedback(str(err) if music else "Command failed. Try again.")
    finally:
        if music:
            state["music_pending"] = False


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
                state["music"] = s.get("music") or {}
                state["music_updated"] = time.monotonic()
                if s.get("chat_colors"):
                    state["colors"].update(s["chat_colors"])
                if s.get("tiktok_handle"):
                    state["tiktok_handle"] = str(s["tiktok_handle"]).lstrip("@").lower()
                vr = s.get("vr_hud") or {}
                state["text_size"] = max(18, min(26, int(vr.get("text_size", 22))))
                if "opacity" in vr:
                    state["desktop_opacity"] = max(20, min(100, int(vr["opacity"])))
                if "scale" in vr:
                    state["desktop_scale"] = max(60, min(160, int(vr["scale"])))
                if vr.get("rows"):
                    state["rows"] = max(2, min(12, int(vr["rows"])))
        except Exception:
            pass
        time.sleep(1.2)


async def ws_listener() -> None:
    while True:
        try:
            async with websockets.connect(WS_URL, open_timeout=5) as ws:
                state["ws_connected"] = True
                state["ws_error"] = ""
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
        except Exception as err:
            state["ws_connected"] = False
            state["ws_error"] = str(err)[:48]
            print(f"Live events disconnected: {err}", file=sys.stderr, flush=True)
            await asyncio.sleep(2)


def queue_page(height, music):
    per_page = (height - HEADER_H - FOOTER_H - BODY_INSET) // (CARD_H + CARD_GAP) - 1
    queue = music.get("queue") or []
    last_page = max(0, (len(queue) - 1) // per_page)
    return min(state["queue_page"], last_page), last_page, per_page


def controls(height, music):
    page, last_page, _ = queue_page(height, music)
    connected = music.get("connected") and time.monotonic() - state["music_updated"] < 5
    available = connected and not state["music_pending"]
    volume = music.get("volume_percent") if connected else None
    mic = state["mic_muted"] if fresh() else None
    location = state["effective_attach"] or state["attach"]
    mic_label = "Mic unknown" if mic is None else ("Mic muted" if mic else "Mic on")
    if state["mic_pending"]:
        mic_label = "Changing mic"

    if state["placement_menu"]:
        music_buttons = [
            ("place_" + mode, None, ATTACH_LABELS[mode], True)
            for mode in ATTACHMENTS
        ]
        opacity = state["opacity"]
        system_buttons = [
            ("opacity_down", None, "Opacity down", opacity > 20),
            ("opacity_up", None, "Opacity up", opacity < 100),
            ("size_down", None, "Size −", state["scale"] > 60),
            ("size_up", None, "Size +", state["scale"] < 160),
            ("placement", None, "Done", True),
        ]
    else:
        music_buttons = [
            ("play", "pause" if music.get("playing") else "play",
             "Pause" if music.get("playing") else "Play", available),
            ("next", "next", "Skip track", available),
            ("quieter", None, "Volume down", available and volume is not None and volume > 0),
            ("louder", None, "Volume up", available and volume is not None and volume < 100),
        ]
        system_buttons = [
            ("tts", "speech", "Stop speech", True),
            ("placement", "vr", f"Place: {ATTACH_LABELS[location]}", True),
            ("grab", None, "Moving panel" if state["grabbing"] else "Grab panel", True),
            ("mic", "muted" if mic else "mic", mic_label, mic is not None and not state["mic_pending"]),
        ]
    for buttons, top in ((music_buttons, height - FOOTER_H + 12),
                         (system_buttons, height - FOOTER_H + 83)):
        band = (WIDTH - 24) // len(buttons)
        for i, button in enumerate(buttons):
            x = 12 + band * i
            yield (*button, (x, top, x + band - (8 if i < len(buttons) - 1 else 0), top + 54))
    if last_page and not state["placement_menu"]:
        yield ("queue_prev", None, "Prev", page > 0, (800, HEADER_H + 5, 870, HEADER_H + 47))
        yield ("queue_next", None, "Next", page < last_page, (880, HEADER_H + 5, 950, HEADER_H + 47))


def hit_test(px, py, height, retained=None):
    for action, _, _, enabled, (x1, y1, x2, y2) in controls(height, state["music"]):
        if retained is not None and action != retained:
            continue
        margin = RELEASE_MARGIN if retained else 0
        if enabled and x1 - margin <= px <= x2 + margin and y1 - margin <= py <= y2 + margin:
            return action
    return None


def compact(value):
    for divisor, suffix in [(10**9, "B"), (10**6, "M"), (1000, "K")]:
        if value >= divisor:
            return f"{value / divisor:.1f}{suffix}"
    return str(value)


def fresh():
    return time.monotonic() - state["last_status"] < 4


def render_hud_image(height=None) -> Image.Image:
    height = current_height() if height is None else height
    music = state["music"]
    page, last_page, per_page = queue_page(height, music)
    rows = per_page + 1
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
    img = Image.new("RGBA", (WIDTH, height), bg + (255,))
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
    line(draw, 24, 37, 195, datetime.now().strftime("TTL · %H:%M"), FONT_HDR, focus)
    line(draw, 232, 37, 202, badge, FONT_HDR, ready if fresh() and state["obs_connected"] else muted)
    stats = "  ·  ".join(f"{compact(state[k])} {k}" for k in ("viewers", "coins", "likes", "follows"))
    if state["grabbing"]:
        status = f"Release to adjust · {ATTACH_LABELS[state['effective_attach'] or state['attach']]}"
    elif now < state["feedback_until"]:
        status = state["feedback"]
    elif state["placement_menu"]:
        status = f"{ATTACH_LABELS[state['attach']]}  ·  Opacity {state['opacity']}%  ·  Size {state['scale']}%"
    else:
        status = stats
    line(draw, 448, 37, 508, status, FONT_STAT, text)

    for x in (12, 496):
        draw.rounded_rectangle((x, HEADER_H, x+472, height-FOOTER_H), 12, fill=panel, outline=border)
    line(draw, 26, HEADER_H + 26, 440, "Live chat", FONT_HDR, text)
    music_status = "Spotify offline"
    if time.monotonic() - state["music_updated"] < 5 and music.get("connected"):
        volume = music.get("volume_percent")
        music_status = f"Volume {volume}%" if volume is not None else "Volume unavailable"
    line(draw, 510, HEADER_H + 26, 288, f"Music  ·  {music_status}", FONT_STAT, text)

    def card(x, row, title, subtitle, stripe=None, active=False, requester=None, handle=None):
        y = HEADER_H + 52 + row * (CARD_H + CARD_GAP)
        draw.rounded_rectangle((x+10, y, x+462, y+CARD_H), 9, fill=widget,
                               outline=focus if active else border, width=2)
        if stripe:
            draw.rounded_rectangle((x+12, y+6, x+17, y+CARD_H-6), 2, fill=stripe)
        line(draw, x+26, y+19, 256 if handle else 422, title, title_font, focus if active else text)
        if handle:
            line(draw, x+292, y+19, 156, handle, FONT_SUB, muted)
        line(draw, x+26, y+48, 256 if requester else 422, subtitle, body_font if stripe else FONT_SUB, text)
        if requester:
            line(draw, x+292, y+48, 156, requester, FONT_SUB, muted)

    chat = list(state["chat"])[-rows:]
    if not chat:
        empty_msg = (
            "Waiting for new live chat…"
            if state["ws_connected"]
            else f"Chat WS reconnecting… {state['ws_error']}"
        )
        line(draw, 36, HEADER_H+66, 420, empty_msg, FONT_TEXT, muted)
    for row, (kind, nick, handle, message) in enumerate(chat):
        stripe = hex_to_rgba(state["colors"].get(kind, "#ef4444"))
        badge = {"moderator": "MOD · ", "streamer": "HOST · ", "follower": "FOLLOW · "}.get(kind, "")
        card(12, row, f"{badge}{nick}", message, stripe, handle=handle)
    def song_card(row, label, song, active=False):
        artist = song.get("artist") or ""
        requester = song.get("requester") if song.get("requester_id") != "spotify" else None
        card(496, row, f"{label} · {song.get('title') or 'Unknown track'}", artist, active=active,
             requester=f"@{requester.lstrip('@')}" if requester else None)

    current = music.get("now_playing")
    if current:
        song_card(0, "Playing" if music.get("playing") else "Paused", current, active=True)
    else:
        line(draw, 520, HEADER_H + 80, 420, "No track playing", FONT_TEXT, muted)
    queue = music.get("queue") or []
    offset = page * per_page
    for row, song in enumerate(queue[offset:offset+per_page], 1):
        index = offset + row
        song_card(row, "Next request" if index == 1 else str(index), song)
    queue_label = f"Request queue · {len(queue)}"
    if last_page:
        queue_label += f"  ·  Page {page + 1} of {last_page + 1}"
    line(draw, 520, height - FOOTER_H - 14, 420, queue_label, FONT_STAT, muted)

    for action, symbol, label, enabled, bounds in controls(height, music):
        x, y, right, bottom = bounds
        center = (y + bottom) // 2
        color = (255, 255, 255) if action == "tts" else (text if enabled else muted)
        pressed = state["pressed"] == action
        outline = text if pressed else (focus if state["hover"] == action else border)
        draw.rounded_rectangle(bounds, 10, fill=primary if action == "tts" else widget,
                               outline=outline, width=4 if pressed else 2)
        mask = SYMBOLS.get(symbol)
        if mask is not None:
            img.paste(color, (x+9, center-14, x+37, center+14), mask)
        inset = 43 if mask is not None else 12
        font = FONT_STAT if state["placement_menu"] else FONT_BTN
        line(draw, x+inset, center, right-x-inset-8, label, font, color)
    if state["cursor"] is not None:
        cx, cy = state["cursor"]
        draw.ellipse((cx - 9, cy - 9, cx + 9, cy + 9), fill=focus, outline=(255, 255, 255, 255), width=2)
    return img


def handle_click(action, placement) -> None:
    if action in ("queue_prev", "queue_next"):
        page, last_page, _ = queue_page(current_height(), state["music"])
        state["queue_page"] = min(last_page, max(0, page + (1 if action == "queue_next" else -1)))
        return
    if action == "placement":
        state["placement_menu"] = not state["placement_menu"]
        return
    if action.startswith("place_"):
        mode = action[6:]
        if mode == state["attach"]:
            placement.reset_position(mode)
            feedback(f"Position reset · {ATTACH_LABELS[mode]}")
        else:
            state["attach"] = mode
        state["placement_menu"] = False
        return
    if action in ("size_down", "size_up"):
        step = 5 if action == "size_up" else -5
        state["scale"] = max(60, min(160, state["scale"] + step))
        return
    if action in ("opacity_down", "opacity_up"):
        step = -5 if action == "opacity_down" else 5
        state["opacity"] = max(20, min(100, state["opacity"] + step))
        return
    if action == "mic":
        state["mic_pending"] = (not state["mic_muted"], time.monotonic() + 4)
    path = {
        "play": "/api/music/play-pause", "next": "/api/music/next",
        "quieter": "/api/music/volume", "louder": "/api/music/volume",
        "tts": "/api/control/tts-abort", "mic": "/api/control/obs-mic-mute",
    }[action]
    payload = {"step": -5 if action == "quieter" else 5} if path.endswith("/volume") else None
    if path.startswith("/api/music/"):
        state["music_pending"] = True
        feedback("Contacting Spotify…")
    threading.Thread(target=post_json, args=(path, payload), daemon=True).start()


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


def subtract(a, b):
    return tuple(x - y for x, y in zip(a, b))


def scale(vector, factor):
    return tuple(x * factor for x in vector)


def rotation_yaw(yaw, origin):
    cosine, sine = math.cos(yaw), math.sin(yaw)
    return ((cosine, 0.0, -sine), (0.0, 1.0, 0.0), (sine, 0.0, cosine), origin)


def matrix_columns(matrix):
    return tuple(tuple(matrix[row][column] for row in range(3)) for column in range(4))


def pose_at(poses, device):
    if device is not None and 0 <= device < len(poses) and poses[device].bPoseIsValid:
        return matrix_columns(poses[device].mDeviceToAbsoluteTracking)
    return None


def native_matrix(vr, transform):
    matrix = vr.HmdMatrix34_t()
    for column, vector in enumerate(transform):
        for row, value in enumerate(vector):
            matrix.m[row][column] = value
    return matrix


def rotate(transform, vector):
    return add(add(scale(transform[0], vector[0]), scale(transform[1], vector[1])),
               scale(transform[2], vector[2]))


def compose(base, local):
    return (*tuple(rotate(base, axis) for axis in local[:3]), add(base[3], rotate(base, local[3])))


def relative_to(base, world):
    return tuple(tuple(dot(axis, vector) for axis in base[:3])
                 for vector in (*world[:3], subtract(world[3], base[3])))


def head_yaw(head, previous):
    x, _, z = head[2]
    return math.atan2(x, z) if math.hypot(x, z) > 0.12 else previous


def tilted_panel(yaw, pitch, center):
    # Positive pitch lifts the normal toward the eyes and tips the top edge away.
    right, up, normal, _ = rotation_yaw(yaw, center)
    c, s = math.cos(pitch), math.sin(pitch)
    return (right, subtract(scale(up, c), scale(normal, s)),
            add(scale(normal, c), scale(up, s)), center)


def facing_head(head, center, fallback_yaw):
    x, y, z = subtract(head[3], center)
    horizontal = math.hypot(x, z)
    yaw = math.atan2(x, z) if horizontal > 0.05 else fallback_yaw
    return tilted_panel(yaw, math.atan2(y, horizontal), center)


def point_on_panel(ray, panel, width, height):
    # The surface owns the coordinate system. Texture upload orientation does not affect hit testing.
    right, up, normal, center = panel
    direction = scale(ray[2], -1)
    facing = dot(direction, normal)
    if facing >= -0.02:
        return None
    distance = dot(subtract(center, ray[3]), normal) / facing
    if not 0 < distance <= 8:
        return None
    offset = subtract(add(ray[3], scale(direction, distance)), center)
    pixels_per_meter = WIDTH / width
    x = WIDTH / 2 + dot(offset, right) * pixels_per_meter
    y = height / 2 - dot(offset, up) * pixels_per_meter
    if 0 <= x < WIDTH and 0 <= y < height:
        return distance, x, y
    return None


class PanelPlacement:
    def __init__(self, vr, overlay, handle):
        self.vr, self.overlay, self.handle = vr, overlay, handle
        self.width = self.base_width = 0.62
        self.world = self.world_pin = self.grab = None
        self.adjustments = {}
        self.anchor = None
        self.world_pin_width = 0.78
        self.key = None
        self.yaw = 0.0
        self.torso_yaw = None

    def reset_position(self, mode):
        if mode == "world":
            # Rebuild the default pin from the current headset pose.
            self.world_pin = None
        else:
            self.adjustments.pop(mode, None)
            if mode == "torso":
                self.torso_yaw = None

    def set_width(self, base_width):
        self.base_width = base_width
        width = base_width * state["scale"] / 100
        if self.width != width or self.key is None:
            self.overlay.setOverlayWidthInMeters(self.handle, width)
            self.width = width

    def set_absolute(self, transform):
        self.overlay.setOverlayTransformAbsolute(
            self.handle, self.vr.TrackingUniverseStanding, native_matrix(self.vr, transform)
        )

    def start_grab(self, device, controller):
        if self.world is None or controller is None:
            return False
        if state["effective_attach"] != state["attach"]:
            feedback("Waiting for the selected controller")
            return False
        mode = state["attach"]
        if mode == "world":
            start = controller[3]
            origin = self.world[3]
        else:
            if self.anchor is None:
                return False
            start = relative_to(self.anchor, controller)[3]
            origin = relative_to(self.anchor, self.world)[3]
        self.grab = (device, start, origin)
        state["grabbing"] = True
        return True

    def finish_grab(self):
        if self.grab is None:
            return
        self.grab = None
        state["grabbing"] = False
        feedback(f"Panel adjusted · {ATTACH_LABELS[state['attach']]}")

    def drag_offset(self, poses, mode, current):
        if self.grab is None:
            return current
        device, start, origin = self.grab
        controller = pose_at(poses, device)
        if controller is None:
            self.finish_grab()
            return current
        # Translate from the original press point. Turning the grabbing hand
        # must never swing the panel around the controller or roll the text.
        point = controller[3] if mode == "world" else relative_to(self.anchor, controller)[3]
        delta = subtract(point, start)
        if mode == "hmd":
            delta = (delta[0], delta[1], 0.0)
        return add(origin, delta)

    def update(self, poses, hands):
        hmd_index = self.vr.k_unTrackedDeviceIndex_Hmd
        head = pose_at(poses, hmd_index)
        if head is not None:
            self.yaw = head_yaw(head, self.yaw)
        mode = state["attach"]
        attachment = DEVICE_ANCHORS.get(mode)
        if attachment and attachment[0] != "hmd" and hands.get(attachment[0]) is None:
            mode = "hmd"
            attachment = DEVICE_ANCHORS[mode]
        if mode != state["effective_attach"]:
            self.finish_grab()
            self.torso_yaw = None
        state["effective_attach"] = mode

        if mode == "torso":
            if head is None:
                self.finish_grab()
                self.anchor = self.world = None
                return
            # Estimate chest position from the headset, locking heading on placement.
            if self.torso_yaw is None:
                self.torso_yaw = self.yaw
            self.anchor = rotation_yaw(self.torso_yaw, head[3])
            self.set_width(0.47)
            offset = self.adjustments.get(mode, (0.0, -0.47, -0.69))
            if self.grab is not None:
                offset = self.drag_offset(poses, mode, offset)
                self.adjustments[mode] = offset
            center = add(head[3], rotate(self.anchor, offset))
            self.world = tilted_panel(self.torso_yaw, math.radians(18), center)
            self.set_absolute(self.world)
            self.key = (mode, None)
            return

        if mode == "world":
            self.anchor = None
            if self.world_pin is None and head is not None:
                view = rotation_yaw(self.yaw, head[3])
                center = add(head[3], rotate(view, (0, -0.30, -1.10)))
                self.world_pin = rotation_yaw(self.yaw, center)
            if self.world_pin is None:
                self.world = None
                return
            self.set_width(self.world_pin_width)
            center = self.drag_offset(poses, mode, self.world_pin[3])
            self.world_pin = (*self.world_pin[:3], center)
            if self.world != self.world_pin or self.key != (mode, None):
                self.set_absolute(self.world_pin)
            self.world = self.world_pin
            self.key = (mode, None)
            return

        hand, default_offset, width = attachment
        device = hmd_index if hand == "hmd" else hands[hand]
        self.anchor = pose_at(poses, device)
        if self.anchor is None or head is None:
            self.finish_grab()
            self.world = None
            return
        self.set_width(width)
        offset = self.adjustments.get(mode, default_offset)
        if self.grab is not None:
            offset = self.drag_offset(poses, mode, offset)
            self.adjustments[mode] = offset
        center = add(self.anchor[3], rotate(self.anchor, offset))
        self.world = (*head[:3], center) if hand == "hmd" else facing_head(head, center, self.yaw)
        self.overlay.setOverlayTransformTrackedDeviceRelative(
            self.handle, device, native_matrix(self.vr, relative_to(self.anchor, self.world))
        )
        self.key = (mode, device)


class OverlayTexture:
    """Keep one OpenGL texture across frames so SteamVR can reuse its shared texture."""

    def __init__(self, vr, glfw, gl):
        self.glfw, self.gl = glfw, gl
        if not glfw.init():
            raise RuntimeError("Could not start OpenGL for the SteamVR HUD")
        glfw.window_hint(glfw.VISIBLE, glfw.FALSE)
        self.window = glfw.create_window(16, 16, "TTL ADVANCE texture", None, None)
        if not self.window:
            glfw.terminate()
            raise RuntimeError("Could not create the SteamVR HUD's OpenGL context")
        glfw.make_context_current(self.window)
        try:
            self.texture_id = int(gl.glGenTextures(1))
            gl.glBindTexture(gl.GL_TEXTURE_2D, self.texture_id)
            gl.glTexParameteri(gl.GL_TEXTURE_2D, gl.GL_TEXTURE_MIN_FILTER, gl.GL_LINEAR)
            gl.glTexParameteri(gl.GL_TEXTURE_2D, gl.GL_TEXTURE_MAG_FILTER, gl.GL_LINEAR)
            self.texture = vr.Texture_t(self.texture_id, vr.TextureType_OpenGL, vr.ColorSpace_Gamma)
            self.size, self.pixels = None, None
        except Exception:
            self.close()
            raise

    def submit(self, overlay, handle, img):
        gl = self.gl
        # Pillow starts at the top row. OpenGL textures start at the bottom row.
        # Flip the pixels so the overlay's mouse and ray coordinates stay unchanged.
        pixels = img.transpose(Image.Transpose.FLIP_TOP_BOTTOM).tobytes()
        if self.size == img.size and self.pixels == pixels:
            return
        gl.glBindTexture(gl.GL_TEXTURE_2D, self.texture_id)
        if self.size != img.size:
            gl.glTexImage2D(gl.GL_TEXTURE_2D, 0, gl.GL_RGBA8, img.width, img.height,
                            0, gl.GL_RGBA, gl.GL_UNSIGNED_BYTE, pixels)
        else:
            gl.glTexSubImage2D(gl.GL_TEXTURE_2D, 0, 0, 0, img.width, img.height,
                               gl.GL_RGBA, gl.GL_UNSIGNED_BYTE, pixels)
        gl.glFinish()
        overlay.setOverlayTexture(handle, self.texture)
        self.size, self.pixels = img.size, pixels

    def close(self):
        self.glfw.destroy_window(self.window)
        self.glfw.terminate()


class NativePointer:
    def __init__(self, vr, system):
        self.vr, self.system = vr, system
        self.input, self.models = vr.VRInput(), vr.VRRenderModels()
        self.tips, self.trigger_axes, self.held, self.hits = {}, {}, {}, {}
        self.release_since = None
        self.active = self.pressed = None

    def reset(self):
        self.release_since = None
        self.held.clear()
        self.hits.clear()
        self.active = self.pressed = None

    def tip(self, hand, device):
        key = (hand, device)
        if key not in self.tips:
            vr = self.vr
            self.tips[key] = None
            try:
                model = self.system.getStringTrackedDeviceProperty(device, vr.Prop_RenderModelName_String)
                source = self.input.getInputSourceHandle("/user/hand/" + hand)
                found, component = self.models.getComponentStateForDevicePath(
                    model, vr.k_pch_Controller_Component_Tip, source, vr.RenderModel_ControllerMode_State_t()
                )
                if found:
                    self.tips[key] = matrix_columns(component.mTrackingToComponentLocal)
            except (vr.error_code.InputError, vr.error_code.TrackedPropertyError):
                pass
        return self.tips[key]

    def point(self, poses, hands, placement, height):
        hits = {}
        if placement.world is not None and placement.grab is None:
            hand_anchor = DEVICE_ANCHORS.get(state["effective_attach"])
            attached = hands.get(hand_anchor[0]) if hand_anchor else None
            for hand, device in hands.items():
                controller = pose_at(poses, device)
                if device == attached or controller is None:
                    continue
                tip = self.tip(hand, device)
                ray = compose(controller, tip) if tip is not None else controller
                point = point_on_panel(ray, placement.world, placement.width, height)
                if point is None:
                    continue
                distance, x, y = point
                if device in self.hits:
                    _, previous_x, previous_y = self.hits[device]
                    x = 0.7 * x + 0.3 * previous_x
                    y = 0.7 * y + 0.3 * previous_y
                hits[device] = (distance, x, y)
        self.hits = hits
        if self.pressed is not None:
            self.active = self.pressed[0]
        elif self.active not in hits:
            self.active = min(hits, key=lambda device: hits[device][0], default=None)

    def action_at(self, device, height, retained=None):
        hit = self.hits.get(device)
        if hit is None:
            return None
        _, x, y = hit
        action = hit_test(x, y, height)
        if retained and action is None:
            return hit_test(x, y, height, retained)
        return action

    def trigger(self, device, down, height, placement, poses, dashboard=False):
        was_down = self.held.get(device, False if dashboard else down)
        self.held[device] = down
        if down and not was_down and self.pressed is None:
            action = self.action_at(device, height)
            if action is not None:
                self.active = device
                self.pressed = (device, action)
                if action == "grab":
                    self.release_since = None
                    if not placement.start_grab(device, pose_at(poses, device)):
                        self.pressed = None
        elif not down and self.pressed and self.pressed[0] == device:
            _, action = self.pressed
            self.pressed = None
            if action == "grab":
                placement.finish_grab()
            elif action == self.action_at(device, height, action):
                handle_click(action, placement)

    def scene_triggers(self, poses, hands, placement, height):
        vr = self.vr
        tracked = set()
        for device in hands.values():
            valid, controller = self.system.getControllerState(device)
            if pose_at(poses, device) is None:
                continue
            if not valid:
                if self.pressed == (device, "grab") and placement.grab is not None:
                    tracked.add(device)
                continue
            tracked.add(device)
            if device not in self.trigger_axes:
                self.trigger_axes[device] = None
                for axis in range(len(controller.rAxis)):
                    try:
                        axis_type = self.system.getInt32TrackedDeviceProperty(device, vr.Prop_Axis0Type_Int32 + axis)
                    except vr.error_code.TrackedPropertyError:
                        continue
                    if axis_type == vr.k_eControllerAxis_Trigger:
                        self.trigger_axes[device] = axis
                        break
            axis = self.trigger_axes[device]
            digital = bool(controller.ulButtonPressed & (1 << vr.k_EButton_SteamVR_Trigger))
            threshold = TRIGGER_RELEASE if self.held.get(device) else TRIGGER_PRESS
            down = digital or (axis is not None and controller.rAxis[axis].x >= threshold)
            if self.pressed == (device, "grab"):
                # Ignore a transient low sample during a continuous squeeze.
                if down:
                    self.release_since = None
                elif self.release_since is None:
                    self.release_since = time.monotonic()
                    continue
                elif time.monotonic() - self.release_since < 0.05:
                    continue
            self.trigger(device, down, height, placement, poses)
        for device in self.held.keys() - tracked:
            self.held.pop(device)
            self.trigger_axes.pop(device, None)
            if self.pressed and self.pressed[0] == device:
                self.pressed = None
                placement.finish_grab()

    def update_feedback(self, height):
        hit = self.hits.get(self.active)
        state["cursor"] = (round(hit[1]), round(hit[2])) if hit else None
        state["hover"] = self.action_at(self.active, height)
        state["pressed"] = None
        if self.pressed:
            device, action = self.pressed
            if action == "grab" or action == self.action_at(device, height, action):
                state["pressed"] = action


def main() -> None:
    parser = argparse.ArgumentParser(description="TTL ADVANCE Standalone SteamVR HUD")
    parser.add_argument("--attach", type=lambda value: LEGACY_ANCHORS.get(value, value), choices=ATTACHMENTS, default="left_hand")
    parser.add_argument("--rows", type=int, default=5, help="Visible height in messages/songs (2..12)")
    parser.add_argument("--opacity", type=int, default=96, help="Panel opacity (20..100 percent)")
    parser.add_argument("--preview", action="store_true", help="Render vr_hud_preview.png without SteamVR")
    parser.add_argument("--scale", type=int, default=100, help="Physical panel size (60..160 percent)")
    args = parser.parse_args()
    state["attach"] = args.attach
    state["opacity"] = max(20, min(100, args.opacity))
    state["scale"] = max(60, min(160, args.scale))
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
        import glfw
        from OpenGL import GL
    except ImportError as err:
        print(f"Missing HUD dependency ({err}). Install with: python -m pip install openvr pillow websockets glfw PyOpenGL")
        sys.exit(2)

    try:
        openvr.init(openvr.VRApplication_Overlay)
    except Exception as err:
        print(f"Could not connect to SteamVR ({err}). Make sure SteamVR is running first!")
        sys.exit(1)

    vrsys = openvr.VRSystem()
    overlay = openvr.IVROverlay()
    handle = overlay.createOverlay("ttl.advance.vrhud", "TTL ADVANCE VR HUD")
    texture = None
    shown = False
    ev = openvr.VREvent_t()
    poses = (openvr.TrackedDevicePose_t * openvr.k_unMaxTrackedDeviceCount)()
    height = 0
    next_draw = 0.0
    previous_controls = None
    last_alpha = None
    desktop_opacity = None
    desktop_scale = None
    try:
        texture = OverlayTexture(openvr, glfw, GL)
        placement = PanelPlacement(openvr, overlay, handle)
        pointer = NativePointer(openvr, vrsys)
        # Dashboard events provide trigger edges. Only the physical controller ray determines where they land.
        # Outside the dashboard, the overlay never enables SteamVR's global laser input mode.
        overlay.setOverlayInputMethod(handle, openvr.VROverlayInputMethod_Mouse)
        while True:
            now = time.monotonic()
            vrsys.getDeviceToAbsoluteTrackingPose(openvr.TrackingUniverseStanding, 0, poses)
            hands = {}
            for hand, role in (("left", openvr.TrackedControllerRole_LeftHand),
                               ("right", openvr.TrackedControllerRole_RightHand)):
                device = vrsys.getTrackedDeviceIndexForControllerRole(role)
                if 0 <= device < len(poses):
                    hands[hand] = device

            dashboard = overlay.isDashboardVisible()
            state["dashboard"] = dashboard
            current_scale = state["desktop_scale"]
            if current_scale is not None and current_scale != desktop_scale:
                desktop_scale = current_scale
                state["scale"] = current_scale
            new_height = current_height()
            controls_key = (dashboard, state["attach"], state["placement_menu"], state["scale"], new_height)
            if controls_key != previous_controls:
                if previous_controls is not None and dashboard != previous_controls[0]:
                    placement.finish_grab()
                if placement.grab is None:
                    pointer.reset()
                previous_controls = controls_key
                next_draw = 0.0
            if height != new_height:
                height = new_height
                mouse_scale = openvr.HmdVector2_t()
                mouse_scale.v[0], mouse_scale.v[1] = WIDTH, height
                overlay.setOverlayMouseScale(handle, mouse_scale)

            current_desktop_opacity = state["desktop_opacity"]
            if current_desktop_opacity is not None and current_desktop_opacity != desktop_opacity:
                desktop_opacity = current_desktop_opacity
                state["opacity"] = desktop_opacity
            if last_alpha != state["opacity"]:
                last_alpha = state["opacity"]
                overlay.setOverlayAlpha(handle, last_alpha / 100)

            placement.update(poses, hands)
            if pointer.pressed and pointer.pressed[1] == "grab" and placement.grab is None:
                pointer.reset()
            pointer.point(poses, hands, placement, height)
            # SteamVR can mask raw trigger values while the dashboard owns input.
            # Keep the original controller captured until its dashboard mouse-up.
            if not dashboard:
                pointer.scene_triggers(poses, hands, placement, height)

            while overlay.pollNextOverlayEvent(handle, ev)[0]:
                if ev.eventType == openvr.VREvent_Quit:
                    return
                if not dashboard:
                    continue
                if ev.eventType == openvr.VREvent_FocusLeave:
                    if placement.grab is None:
                        pointer.reset()
                    continue
                if (ev.eventType in (openvr.VREvent_MouseButtonDown, openvr.VREvent_MouseButtonUp)
                        and ev.data.mouse.button == openvr.VRMouseButton_Left):
                    device = ev.trackedDeviceIndex
                    if device not in hands.values():
                        device = pointer.pressed[0] if pointer.pressed else pointer.active
                    if device is not None:
                        pointer.trigger(device, ev.eventType == openvr.VREvent_MouseButtonDown,
                                        height, placement, poses, dashboard=True)
            pointer.update_feedback(height)

            if now >= next_draw:
                texture.submit(overlay, handle, render_hud_image(height))
                if not shown and placement.world is not None:
                    overlay.showOverlay(handle)
                    shown = True
                    print("TTL ADVANCE SteamVR HUD is visible to SteamVR.", flush=True)
                next_draw = now + (0.033 if state["cursor"] is not None or state["grabbing"] else 0.12)
            glfw.poll_events()
            time.sleep(1 / 60)
    except KeyboardInterrupt:
        pass
    finally:
        try:
            overlay.destroyOverlay(handle)
        finally:
            try:
                if texture is not None:
                    texture.close()
            finally:
                openvr.shutdown()


if __name__ == "__main__":
    main()
