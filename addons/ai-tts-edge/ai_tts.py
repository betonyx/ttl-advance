"""TTL ADVANCE — Lightweight Neural AI Voice Addon (Edge-TTS, 0 local GPU/RAM).

Requirements:
    pip install edge-tts websockets

Listens to ws://127.0.0.1:17845/ws/events for `!ai <text>` chat commands (or gifts),
synthesizes a neural voice MP3, uploads it to TTL ADVANCE's `/api/assets/upload`,
and triggers OBS playback via `/api/control/tts-speak` (fully respecting PANIC MUTE TTS).
"""

from __future__ import annotations

import asyncio
import json
import os
import sys
import tempfile
import urllib.request

try:
    import edge_tts
    import websockets
except ImportError as err:
    print(f"Missing dependency ({err}). Install with: pip install edge-tts websockets")
    sys.exit(2)

API_BASE = os.environ.get("TTL_API_BASE", "http://127.0.0.1:17845")
WS_URL = API_BASE.replace("http://", "ws://") + "/ws/events"
VOICE = os.environ.get("TTL_AI_VOICE", "es-MX-DaliaNeural")
COMMAND = os.environ.get("TTL_AI_CMD", "!ai")


async def synthesize_and_play(text: str) -> None:
    fname = f"ai_tts_{abs(hash(text)) % 100000}.mp3"
    tmp = os.path.join(tempfile.gettempdir(), fname)
    comm = edge_tts.Communicate(text[:160], VOICE)
    await comm.save(tmp)

    with open(tmp, "rb") as f:
        data = f.read()
    up_req = urllib.request.Request(f"{API_BASE}/api/assets/upload?name={fname}", method="POST", data=data)
    with urllib.request.urlopen(up_req, timeout=5):
        pass

    payload = json.dumps({"text": text, "audio_url": f"/assets/{fname}"}).encode("utf-8")
    sp_req = urllib.request.Request(
        f"{API_BASE}/api/control/tts-speak",
        method="POST",
        data=payload,
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(sp_req, timeout=5):
        pass


async def main() -> None:
    print(f"TTL ADVANCE AI-TTS Addon connected ({VOICE}, trigger: {COMMAND})")
    while True:
        try:
            async with websockets.connect(WS_URL) as ws:
                async for raw in ws:
                    msg = json.loads(raw)
                    if msg.get("event") == "chat":
                        txt = msg["data"]["text"].strip()
                        if txt.lower().startswith(COMMAND.lower() + " "):
                            spoken = txt[len(COMMAND):].strip()
                            if spoken:
                                await synthesize_and_play(spoken)
        except Exception:
            await asyncio.sleep(2)


if __name__ == "__main__":
    asyncio.run(main())
