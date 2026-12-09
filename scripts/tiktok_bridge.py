"""TTL ADVANCE — Read-Only TikTok Live Python Bridge (TikTokLive >= 7.0.0).

Strictly read-only (NEVER uses session cookies).
Reads target handle exclusively from environment variable:
  - TTL_BRIDGE_USERNAME (required)
Emits newline-delimited JSON (NDJSON) on stdout for the Rust core.
"""

from __future__ import annotations

import asyncio
from collections import deque
import json
import os
import sys
from typing import Any

DEFAULT_RETRY_SECS = 4
DEVICE_BLOCKED_BASE_SECS = 30
DEVICE_BLOCKED_MAX_SECS = 120


def emit(payload: dict[str, Any]) -> None:
    sys.stdout.write(json.dumps(payload, ensure_ascii=False) + "\n")
    sys.stdout.flush()


try:
    from TikTokLive import TikTokLiveClient
    from TikTokLive.events import (
        CommentEvent,
        ConnectEvent,
        DisconnectEvent,
        FollowEvent,
        GiftEvent,
        LikeEvent,
        RoomUserSeqEvent,
    )
except ImportError as err:
    emit({
        "type": "status",
        "connected": False,
        "code": "MISSING_DEPS",
        "text": f'TikTokLive not installed ({err}). Run: pip install "TikTokLive>=7.0.0"',
    })
    sys.exit(2)

try:
    from TikTokLive.events import JoinEvent
except ImportError:
    JoinEvent = None


try:
    from TikTokLive.events import EmoteChatEvent
except ImportError:
    EmoteChatEvent = None


def extract_user(user: Any) -> tuple[str, str, str, bool]:
    """Returns (numeric_id, username, nickname, is_moderator)."""
    def first_text(*fields: str) -> str:
        for field in fields:
            if value := str(getattr(user, field, "") or "").strip():
                return value
        return ""

    numeric_id = first_text("id", "id_str", "user_id") or "0"
    username = first_text("unique_id", "display_id", "username")
    nickname = first_text("nickname", "display_name", "name") or username
    if not username:
        username = numeric_id if numeric_id != "0" else "unknown"
    user_attr = getattr(user, "user_attr", None) or getattr(user, "user_attributes", None)
    is_mod = bool(
        getattr(user_attr, "is_admin", False)
        or getattr(user, "is_moderator", False)
    )
    return numeric_id, username, nickname or username, is_mod


def comment_with_emotes(text: str, count: int) -> str:
    if not count:
        return text
    placeholder = "[TikTok emote]"
    embedded = min(count, text.count("\ufffc"))
    text = text.replace("\ufffc", placeholder, embedded)
    remaining = count - embedded
    if remaining:
        suffix = placeholder if remaining == 1 else f"[{remaining} TikTok emotes]"
        text = f"{text} {suffix}".strip()
    return text


def is_device_blocked(err_text: str) -> bool:
    low = err_text.lower()
    return "device_blocked" in low or "device blocked" in low


class ReadOnlyBridge:
    def __init__(self, username: str) -> None:
        self.username = username.lstrip("@").strip()
        self.seen_ids: deque[Any] = deque(maxlen=600)
        self.seen_set: set[Any] = set()
        self.blocked_streak = 0

    def is_dup(self, msg_id: Any) -> bool:
        if not msg_id:
            return False
        if msg_id in self.seen_set:
            return True
        if len(self.seen_ids) == self.seen_ids.maxlen:
            self.seen_set.discard(self.seen_ids.popleft())
        self.seen_ids.append(msg_id)
        self.seen_set.add(msg_id)
        return False

    async def run_forever(self) -> None:
        while True:
            emit({"type": "status", "connected": False, "text": f"Connecting to @{self.username}..."})
            retry_secs = DEFAULT_RETRY_SECS
            try:
                client = TikTokLiveClient(unique_id=self.username)

                @client.on(ConnectEvent)
                async def on_connect(event: ConnectEvent) -> None:
                    self.blocked_streak = 0
                    room_id = str(getattr(event, "room_id", "") or getattr(client, "room_id", "") or "")
                    emit({
                        "type": "status",
                        "connected": True,
                        "room_id": room_id,
                        "text": f"Connected to @{self.username}",
                    })

                @client.on(DisconnectEvent)
                async def on_disconnect(_: DisconnectEvent) -> None:
                    emit({"type": "status", "connected": False, "text": "Disconnected, reconnecting..."})

                def emit_comment(event: Any, text: str) -> None:
                    msg_id = getattr(getattr(event, "common", None), "msg_id", None)
                    if not text or self.is_dup(msg_id):
                        return
                    uid, username, nickname, is_mod = extract_user(getattr(event, "user", None))
                    emit({
                        "type": "comment",
                        "msg_id": str(msg_id or ""),
                        "user_id": uid,
                        "username": username,
                        "nickname": nickname,
                        "is_moderator": is_mod,
                        "text": text,
                    })

                @client.on(CommentEvent)
                async def on_comment(event: CommentEvent) -> None:
                    text = (getattr(event, "comment", "") or getattr(event, "content", "")).strip()
                    emotes = getattr(event, "emotes", None) or ()
                    emit_comment(event, comment_with_emotes(text, len(emotes)))

                if EmoteChatEvent is not None:
                    @client.on(EmoteChatEvent)
                    async def on_emote(event: EmoteChatEvent) -> None:
                        emotes = getattr(event, "emote_list", None) or ()
                        emit_comment(event, comment_with_emotes("", max(1, len(emotes))))

                @client.on(GiftEvent)
                async def on_gift(event: GiftEvent) -> None:
                    if getattr(event, "streaking", False):
                        return
                    msg_id = getattr(getattr(event, "common", None), "msg_id", None)
                    if self.is_dup(msg_id):
                        return
                    uid, username, nickname, _ = extract_user(getattr(event, "user", None))
                    gift = getattr(event, "gift", None)
                    emit({
                        "type": "gift",
                        "user_id": uid,
                        "username": username,
                        "nickname": nickname,
                        "gift": str(getattr(gift, "name", "Gift") or "Gift"),
                        "coins": int(getattr(gift, "diamond_count", 1) or 1),
                        "repeat_count": int(getattr(event, "repeat_count", 1) or 1),
                    })

                @client.on(FollowEvent)
                async def on_follow(event: FollowEvent) -> None:
                    msg_id = getattr(getattr(event, "common", None), "msg_id", None)
                    if self.is_dup(msg_id):
                        return
                    uid, username, nickname, _ = extract_user(getattr(event, "user", None))
                    emit({
                        "type": "follow",
                        "user_id": uid,
                        "username": username,
                        "nickname": nickname,
                    })

                @client.on(LikeEvent)
                async def on_like(event: LikeEvent) -> None:
                    uid, username, _, _ = extract_user(getattr(event, "user", None))
                    emit({
                        "type": "like",
                        "user_id": uid,
                        "username": username,
                        "count": int(getattr(event, "count", 1) or 1),
                        "total": int(getattr(event, "total", 0) or 0),
                    })

                if JoinEvent is not None:
                    @client.on(JoinEvent)
                    async def on_join(event: Any) -> None:
                        uid, username, nickname, _ = extract_user(getattr(event, "user", None))
                        if username and username != "anon":
                            emit({
                                "type": "join",
                                "user_id": uid,
                                "username": username,
                                "nickname": nickname,
                            })

                @client.on(RoomUserSeqEvent)
                async def on_viewers(event: RoomUserSeqEvent) -> None:
                    total = int(getattr(event, "m_total", 0) or getattr(event, "total", 0) or 0)
                    emit({"type": "viewers", "count": max(total, 0)})

                await client.connect(process_connect_events=False, fetch_room_info=True)
            except Exception as err:
                err_str = f"{type(err).__name__}: {err}"
                if is_device_blocked(err_str):
                    self.blocked_streak += 1
                    retry_secs = min(DEVICE_BLOCKED_BASE_SECS * self.blocked_streak, DEVICE_BLOCKED_MAX_SECS)
                    emit({
                        "type": "status",
                        "connected": False,
                        "code": "DEVICE_BLOCKED",
                        "text": f"TikTok device_blocked — retrying in {retry_secs}s",
                    })
                else:
                    emit({
                        "type": "status",
                        "connected": False,
                        "code": "ERROR",
                        "text": err_str[:160],
                    })

            await asyncio.sleep(retry_secs)


if __name__ == "__main__":
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    target = os.environ.get("TTL_BRIDGE_USERNAME", "").strip()
    if not target:
        emit({"type": "status", "connected": False, "code": "CONFIG", "text": "TTL_BRIDGE_USERNAME is empty"})
        sys.exit(2)
    try:
        asyncio.run(ReadOnlyBridge(target).run_forever())
    except KeyboardInterrupt:
        pass
