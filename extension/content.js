// TTL ADVANCE — MV3 Content Script for www.tiktok.com/@<user>/live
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
      await chrome.storage.local.set({
        bridgeToken: token,
        bridgePort: port || 17846,
        bridgeLivePath: window.location.pathname.replace(/\/$/, "").toLowerCase(),
      });
      await chrome.runtime.sendMessage({ type: "ttl_config_updated" });
    }
  }

  const MORE = '[data-e2e="more-action-button"], [aria-haspopup="dialog"], [aria-haspopup="menu"], [aria-label], [title]';
  const DIALOG = '[data-floating-ui-portal] :is([role="dialog"], [role="menu"]), [role="alertdialog"], [aria-modal="true"]';
  const INTERACTION = '[data-testid="tux-web-interaction-container"]';

  function isVisible(el) {
    if (!(el instanceof HTMLElement) || el.closest('[inert], [data-floating-ui-inert], [aria-hidden="true"]')) {
      return false;
    }
    const { width, height } = el.getBoundingClientRect();
    const style = getComputedStyle(el);
    return width > 0 && height > 0 && style.visibility === "visible" && style.opacity !== "0";
  }

  function isEnabled(el) {
    return !el.closest(':disabled, [aria-disabled="true"]') && getComputedStyle(el).pointerEvents !== "none";
  }

  function findChatComposer() {
    const editable = ':is([contenteditable="true"], [contenteditable="plaintext-only"], textarea, input[type="text"], input:not([type]))';
    const selectors = [
      ':is([data-e2e="comment-input"], [data-e2e="live-chat-input"])',
      '[contenteditable][role="textbox"]',
      '[contenteditable][data-placeholder]',
      'textarea[placeholder], input[placeholder]',
    ];
    for (const [index, selector] of selectors.entries()) {
      for (const node of document.querySelectorAll(selector)) {
        const el = node.matches(editable) ? node : node.querySelector(editable);
        if (!isVisible(el)) continue;
        const label = ["placeholder", "data-placeholder", "aria-label"].map((attr) => el.getAttribute(attr)).join(" ");
        if (index === 0 || /escribe algo|di algo|say something|add comment|comentario|chat/i.test(label)) return el;
      }
    }
    const fallback = [...document.querySelectorAll('[contenteditable="true"], [contenteditable="plaintext-only"]')]
      .filter(isVisible);
    return fallback.length === 1 && document.querySelector('[data-e2e="chat-message"]') ? fallback[0] : null;
  }

  function chatValue(el) {
    return (el.value ?? el.textContent ?? "").trim();
  }

  function findSendButton(composer) {
    const explicit = '[data-e2e="comment-post"], [data-e2e="live-chat-send"], button[data-e2e*="send"]';
    const buttons = 'button, [role="button"], [aria-label], [title]';
    let node = composer.parentElement;
    for (let depth = 0; node && node !== document.body && depth < 5; depth++, node = node.parentElement) {
      const match = [...node.querySelectorAll(explicit + ", " + buttons)].find((btn) => {
        const label = (btn.getAttribute("aria-label") || btn.getAttribute("title") || btn.textContent || "").trim();
        return isVisible(btn) && (btn.matches(explicit) || /^(send|enviar|post|publicar)(?: (message|comment|mensaje|comentario))?$/i.test(label));
      });
      if (match) return match;
    }
    return [...document.querySelectorAll('[data-e2e="comment-post"], [data-e2e="live-chat-send"]')].find(isVisible);
  }

  function hasCaptcha() {
    return Boolean(document.querySelector('#captcha_container, [id*="captcha"], .captcha_verify_container'));
  }

  async function waitFor(read, timeout = 900) {
    const end = performance.now() + timeout;
    do {
      const value = read();
      if (value || hasCaptcha()) return value;
      await sleep(50);
    } while (performance.now() < end);
    return null;
  }

  async function sendChat(text) {
    const message = String(text || "").trim();
    if (!message) return { ok: false, error: "Chat message is empty" };
    const input = findChatComposer();
    if (!input) return { ok: false, error: "Chat composer not found" };
    const draft = chatValue(input);
    if (draft && draft !== message) {
      return { ok: false, error: "Chat composer has an unsent draft. Send or clear it first." };
    }

    input.focus({ preventScroll: true });
    if (!draft) {
      if (input instanceof HTMLInputElement || input instanceof HTMLTextAreaElement) {
        const proto = input instanceof HTMLInputElement ? HTMLInputElement.prototype : HTMLTextAreaElement.prototype;
        Object.getOwnPropertyDescriptor(proto, "value").set.call(input, message);
        input.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: message }));
      } else {
        const selection = window.getSelection();
        const range = document.createRange();
        range.selectNodeContents(input);
        selection.removeAllRanges();
        selection.addRange(range);
        if (!document.execCommand("insertText", false, message)) {
          input.textContent = message;
          input.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: message }));
        }
      }
    }

    const ready = await waitFor(() => {
      const composer = findChatComposer();
      if (!composer || chatValue(composer) !== message) return null;
      const button = findSendButton(composer);
      return button && isEnabled(button) ? { button } : null;
    }, 650);
    if (hasCaptcha()) return captchaBlocked();
    if (ready) {
      ready.button.click();
    } else {
      const composer = findChatComposer();
      if (!composer || chatValue(composer) !== message) return { ok: false, error: "TikTok did not accept the chat text" };
      if (findSendButton(composer)) return { ok: false, error: "TikTok's Send button is disabled" };
      const enter = { key: "Enter", code: "Enter", keyCode: 13, which: 13, bubbles: true, cancelable: true };
      composer.dispatchEvent(new KeyboardEvent("keydown", enter));
      composer.dispatchEvent(new KeyboardEvent("keyup", enter));
    }

    const cleared = await waitFor(() => {
      const composer = findChatComposer();
      return composer && !chatValue(composer);
    }, 2000);
    return cleared ? { ok: true } : { ok: false, error: "TikTok kept the message in the composer. Check the live tab before retrying." };
  }

  const normalize = (value) => String(value || "").trim().replace(/^@/, "").toLowerCase();

  function findLatestMessageRow(targetUser, targetNickname) {
    const user = normalize(targetUser);
    const nick = normalize(targetNickname);
    const rows = [...document.querySelectorAll('[data-e2e="chat-message"]')].filter(isVisible).reverse();
    const candidates = rows.map((row) => {
      const owner = row.querySelector('[data-e2e="message-owner-name"]');
      const link = owner?.closest('a[href^="/@"]') || owner?.querySelector('a[href^="/@"]');
      const handle = link ? normalize(link.getAttribute("href").split("/")[1]) : "";
      return { row, handle, names: [normalize(owner?.title), normalize(owner?.textContent)] };
    });
    const exact = candidates.find((entry) => user && entry.handle === user)
      || candidates.find((entry) => !entry.handle && user && entry.names.includes(user));
    if (exact) return exact.row;
    // A linked handle takes precedence over a shared display name.
    const matchingNick = candidates.filter((entry) => nick && entry.names.includes(nick));
    if (matchingNick.some((entry) => entry.handle)) return null;
    return matchingNick[0]?.row;
  }

  function visibleDialogs() {
    return [...document.querySelectorAll(DIALOG)].filter(isVisible);
  }

  function visibleMoreButtons() {
    const moreLabel = /^(more(?: actions| options)?|más(?: acciones| opciones)?|⋯|…|\.\.\.)$/i;
    return [...document.querySelectorAll(MORE)].filter((btn) => {
      if (!isVisible(btn) || btn.closest('[data-e2e="chat-message"]')) return false;
      if (btn.matches('[data-e2e="more-action-button"]')) return true;
      const label = (btn.getAttribute("aria-label") || btn.getAttribute("title") || btn.textContent || "").trim();
      if (moreLabel.test(label)) return true;
      return btn.hasAttribute("aria-haspopup") && !label && btn.querySelector("svg");
    });
  }

  function findAction(dialog, action) {
    const match = action === "ban" ? /^(bloquear|block|ban)\b/i : /^(silenciar|mute)\b/i;
    return [...dialog.querySelectorAll('.tux-menu-item, [role="menuitem"]')]
      .filter(isVisible).find((item) => match.test(item.textContent.trim()));
  }

  async function executeModAction(action, targetUser, targetNickname) {
    if (action !== "mute" && action !== "ban") return { ok: false, error: "Unsupported moderation action" };
    const row = findLatestMessageRow(targetUser, targetNickname);
    if (!row) return { ok: false, error: "Viewer's message was not found in the live chat" };

    const initialDialogs = new Set(visibleDialogs());
    const initialButtons = new Set(visibleMoreButtons());
    const latestMenu = () => visibleDialogs().reverse().find((el) => !initialDialogs.has(el) && findAction(el, action));
    const profileButton = () => {
      const candidates = visibleMoreButtons().filter((btn) => !initialButtons.has(btn) && isEnabled(btn));
      return candidates.length === 1 ? candidates[0] : null;
    };

    const more = row.querySelector('[data-e2e="more-action-button"]');
    if (more) {
      for (const event of ["mouseenter", "mouseover", "mousemove"]) {
        row.dispatchEvent(new MouseEvent(event, { bubbles: true }));
      }
      await sleep(120);
      if (hasCaptcha()) return captchaBlocked();
      more.click();
    } else {
      row.querySelector('[data-e2e="message-owner-name"]')?.click();
    }
    let opened = await waitFor(() => latestMenu() || profileButton());
    if (!opened && more && row.isConnected && !hasCaptcha() &&
        !visibleDialogs().some((dialog) => !initialDialogs.has(dialog))) {
      row.querySelector('[data-e2e="message-owner-name"]')?.click();
      opened = await waitFor(() => latestMenu() || profileButton());
    }
    if (hasCaptcha()) return captchaBlocked();
    if (opened && !findAction(opened, action)) {
      opened.click();
      opened = await waitFor(latestMenu);
    }
    const item = opened && findAction(opened, action);
    if (!item) return { ok: false, error: "TikTok did not open the viewer's moderation menu. Check your live role." };

    const beforeAction = new Set(visibleDialogs());
    if (hasCaptcha()) return captchaBlocked();
    const clickable = item.querySelector(INTERACTION) || item;
    if (!isEnabled(clickable)) return { ok: false, error: "TikTok disabled this moderation action" };
    clickable.click();

    const confirmation = await waitFor(() =>
      visibleDialogs().reverse().find((dialog) => !beforeAction.has(dialog) &&
        !dialog.querySelector('.tux-menu-item, [role="menuitem"]')), 700);
    if (hasCaptcha()) return captchaBlocked();
    if (confirmation) {
      const match = action === "ban"
        ? /^(confirm|confirmar|block(?: user)?|bloquear(?: usuario)?|ban)$/i
        : /^(confirm|confirmar|mute(?: user)?|silenciar(?: usuario)?)$/i;
      const yes = [...confirmation.querySelectorAll('button, [role="button"], ' + INTERACTION)]
        .find((btn) => isVisible(btn) && isEnabled(btn) && match.test(btn.textContent.trim()));
      if (!yes) return { ok: false, error: "TikTok opened an unrecognized moderation confirmation" };
      yes.click();
      if (!await waitFor(() => !isVisible(confirmation))) {
        return { ok: false, error: "TikTok did not close the moderation confirmation" };
      }
    } else if (isVisible(opened)) {
      return { ok: false, error: "TikTok did not accept the moderation selection" };
    }
    return { ok: true };
  }

  function captchaBlocked() {
    return { ok: false, error: "CAPTCHA detected", safety_blocked: true };
  }

  let writing = false;
  chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
    if (msg.type !== "send_chat" && msg.type !== "mod_action") return false;
    if (hasCaptcha() || writing) {
      sendResponse(hasCaptcha() ? captchaBlocked() : { ok: false, error: "Another TikTok action is in progress" });
      return false;
    }
    writing = true;
    const result = chrome.storage.local.get("bridgeLivePath").then(({ bridgeLivePath }) => {
      const path = window.location.pathname.replace(/\/$/, "").toLowerCase();
      if (!/^\/@[^/]+\/live$/.test(path) || (bridgeLivePath && path !== bridgeLivePath)) {
        return { ok: false, error: "Open the paired TikTok Live tab before writing to chat" };
      }
      return msg.type === "send_chat"
        ? sendChat(msg.text)
        : executeModAction(msg.action, msg.target_user, msg.target_nickname);
    });
    result.then(
      (response) => sendResponse(hasCaptcha() ? captchaBlocked() : response),
      (err) => sendResponse({ ok: false, error: err.message || "TikTok action failed" })
    ).catch(handleExtensionError).finally(() => { writing = false; });
    return true;
  });

  let readinessTimer;
  function handleExtensionError(error) {
    if (!chrome.runtime?.id || /extension context invalidated/i.test(error?.message || "")) {
      clearInterval(readinessTimer);
      return;
    }
    console.warn("TTL ADVANCE bridge messaging failed:", error?.message || error);
  }

  async function reportReady() {
    if (!chrome.runtime?.id) {
      clearInterval(readinessTimer);
      return;
    }
    if (!/^\/@[^/]+\/live\/?$/i.test(window.location.pathname)) return;
    const ready = Boolean(findChatComposer() || document.querySelector('[data-e2e="chat-message"]'));
    try {
      await chrome.runtime.sendMessage({ type: "ttl_tab_ready", ready });
    } catch (error) {
      handleExtensionError(error);
    }
  }

  readinessTimer = setInterval(reportReady, 2500);
  function pairAndReport() {
    return extractAutoPairing().catch(handleExtensionError).then(reportReady);
  }
  window.addEventListener("hashchange", pairAndReport);
  pairAndReport();
})();
