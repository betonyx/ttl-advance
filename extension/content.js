// TTL ADVANCE — MV3 Content Script for www.tiktok.com/@<user>/live
// Verified selectors from Analisis/tiktok_dom_states.html:
//   - Row: [data-e2e="chat-message"]
//   - Owner: [data-e2e="message-owner-name"]
//   - Menu button: [data-e2e="more-action-button"]
//   - Popover items: [data-floating-ui-portal] [role="dialog"] .tux-menu-item
//     * Mute: "Silenciar - LIVE completo" / "Mute"
//     * Ban:  "Bloquear" / "Block"

(() => {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

  async function extractAutoPairing() {
    const rawHash = window.location.hash || "";
    if (!rawHash.includes("ttl_token=")) return;
    const params = new URLSearchParams(rawHash.replace(/^#/, ""));
    const token = (params.get("ttl_token") || "").trim();
    const port = Number.parseInt(params.get("ttl_port") || "17846", 10);
    try {
      window.history.replaceState(null, "", `${window.location.pathname}${window.location.search}`);
    } catch {}
    if (token) {
      await chrome.storage.local.set({ bridgeToken: token, bridgePort: port || 17846 });
      chrome.runtime.sendMessage({ type: "ttl_config_updated" });
    }
  }

  function isVisible(el) {
    if (!el || !(el instanceof HTMLElement)) return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0;
  }

  function findChatComposer() {
    const selectors = [
      '[data-e2e="comment-input"] [contenteditable="true"]',
      '[data-e2e="comment-input"] [contenteditable="plaintext-only"]',
      '[data-e2e="comment-input"] [role="textbox"]',
      '[contenteditable="true"][role="textbox"]',
    ];
    for (const sel of selectors) {
      const el = document.querySelector(sel);
      if (isVisible(el)) return el;
    }
    return null;
  }

  function hasCaptcha() {
    return Boolean(document.querySelector('#captcha_container, [id*="captcha"], .captcha_verify_container'));
  }

  async function sendChat(text) {
    if (hasCaptcha()) return { ok: false, error: "CAPTCHA detected", safety_blocked: true };
    const input = findChatComposer();
    if (!input) return { ok: false, error: "Chat composer not found" };

    input.focus();
    document.execCommand("selectAll", false);
    document.execCommand("insertText", false, text);
    input.dispatchEvent(new InputEvent("input", { bubbles: true, data: text }));
    await sleep(120);

    const postBtn = document.querySelector('[data-e2e="comment-post"]');
    if (postBtn && isVisible(postBtn)) {
      postBtn.click();
    } else {
      input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", code: "Enter", bubbles: true }));
    }
    return { ok: true };
  }

  function findLatestMessageRow(targetUser, targetNickname) {
    const needleUser = (targetUser || "").trim().replace(/^@/, "").toLowerCase();
    const needleNick = (targetNickname || "").trim().toLowerCase();
    const rows = Array.from(document.querySelectorAll('[data-e2e="chat-message"]'));
    for (let i = rows.length - 1; i >= 0; i -= 1) {
      const owner = rows[i].querySelector('[data-e2e="message-owner-name"]');
      if (!owner) continue;
      const title = (owner.getAttribute("title") || "").trim().toLowerCase();
      const text = (owner.textContent || "").trim().toLowerCase();
      if (
        (needleUser && (title === needleUser || text === needleUser)) ||
        (needleNick && (title === needleNick || text === needleNick))
      ) {
        return rows[i];
      }
    }
    return null;
  }

  async function executeModAction(action, targetUser, targetNickname) {
    if (hasCaptcha()) return { ok: false, error: "CAPTCHA detected", safety_blocked: true };

    const row = findLatestMessageRow(targetUser, targetNickname);
    if (!row) {
      return { ok: false, error: `User @${targetUser} not found in visible chat DOM` };
    }

    const moreBtn = row.querySelector('[data-e2e="more-action-button"]');
    if (!moreBtn) {
      return { ok: false, error: "Message action button [data-e2e='more-action-button'] not found" };
    }

    row.dispatchEvent(new MouseEvent("mouseenter", { bubbles: true }));
    moreBtn.click();
    await sleep(220);

    const items = Array.from(
      document.querySelectorAll('[data-floating-ui-portal] [role="dialog"] .tux-menu-item')
    );
    const matchers =
      action === "ban"
        ? [/bloquear/i, /\bblock\b/i, /\bban\b/i]
        : [/silenciar/i, /\bmute\b/i];

    const targetItem = items.find((item) => {
      const txt = (item.textContent || "").trim();
      return matchers.some((rx) => rx.test(txt));
    });

    if (!targetItem) {
      document.body.click();
      return { ok: false, error: `Popover option for '${action}' not found` };
    }

    targetItem.click();
    await sleep(150);
    return { ok: true };
  }

  chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
    if (msg.type === "send_chat") {
      sendChat(msg.text).then(sendResponse);
      return true;
    }
    if (msg.type === "mod_action") {
      executeModAction(msg.action, msg.target_user, msg.target_nickname).then(sendResponse);
      return true;
    }
    return false;
  });

  extractAutoPairing();
  setInterval(() => {
    const ready = Boolean(findChatComposer());
    chrome.runtime.sendMessage({ type: "ttl_tab_ready", ready }, () => {
      void chrome.runtime.lastError;
    });
  }, 3000);
})();
