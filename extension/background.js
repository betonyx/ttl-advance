// TTL ADVANCE — MV3 Background Service Worker
// Connects to 127.0.0.1:<port>/bridge with a 6-attempt reconnect circuit breaker.

const MAX_RECONNECT_ATTEMPTS = 6;
let ws = null;
let attempts = 0;
let reconnectTimer = null;
let liveTabId = null;
let lastReady = false;
let lastPageUrl = null;
let statusText = "Idle";

async function loadConfig() {
  const data = await chrome.storage.local.get(["bridgePort", "bridgeToken"]);
  return {
    port: data.bridgePort || 17846,
    token: data.bridgeToken || "",
  };
}

function sendHello() {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: "hello", ready: lastReady, page_url: lastPageUrl }));
  }
}

async function connect(resetAttempts = false) {
  if (resetAttempts) attempts = 0;
  if (reconnectTimer) {
    clearTimeout(reconnectTimer);
    reconnectTimer = null;
  }
  const { port, token } = await loadConfig();
  if (!token) {
    statusText = "Waiting for auto-pairing from TTL ADVANCE";
    return;
  }
  if (ws && (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING)) {
    ws.close();
  }

  statusText = `Connecting (${attempts + 1}/${MAX_RECONNECT_ATTEMPTS})...`;
  ws = new WebSocket(`ws://127.0.0.1:${port}/bridge?token=${encodeURIComponent(token)}`);

  ws.onopen = () => {
    attempts = 0;
    statusText = "Connected";
    sendHello();
  };

  ws.onmessage = (ev) => {
    let msg;
    try {
      msg = JSON.parse(ev.data);
    } catch {
      return;
    }
    if (msg.type === "ping") {
      ws.send(JSON.stringify({ type: "pong" }));
      return;
    }
    if (msg.type === "send_chat" || msg.type === "mod_action") {
      forwardToLiveTab(msg);
    }
  };

  ws.onclose = () => {
    ws = null;
    attempts += 1;
    if (attempts >= MAX_RECONNECT_ATTEMPTS) {
      statusText = `Stopped after ${MAX_RECONNECT_ATTEMPTS} attempts (click Reconnect)`;
      return;
    }
    statusText = `Disconnected — retry ${attempts}/${MAX_RECONNECT_ATTEMPTS}`;
    reconnectTimer = setTimeout(() => connect(false), Math.min(2000 * attempts, 10000));
  };

  ws.onerror = () => {
    // handled by onclose
  };
}

async function forwardToLiveTab(msg) {
  let tabId = liveTabId;
  if (tabId == null) {
    const tabs = await chrome.tabs.query({ url: "https://www.tiktok.com/*/live*" });
    if (tabs.length > 0) tabId = tabs[0].id;
  }
  if (tabId == null) {
    replyResult(msg.id, false, "No active www.tiktok.com/@user/live tab found", false);
    return;
  }
  chrome.tabs.sendMessage(tabId, msg, (resp) => {
    if (chrome.runtime.lastError || !resp) {
      replyResult(msg.id, false, chrome.runtime.lastError?.message || "No response from live tab", false);
      return;
    }
    replyResult(msg.id, !!resp.ok, resp.error || null, !!resp.safety_blocked);
  });
}

function replyResult(id, ok, error, safety_blocked) {
  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.send(JSON.stringify({ type: "action_result", id, ok, error, safety_blocked }));
  }
}

chrome.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  if (msg.type === "ttl_config_updated") {
    connect(true);
    sendResponse({ ok: true });
    return false;
  }
  if (msg.type === "ttl_tab_ready") {
    if (sender.tab?.id != null && /www\.tiktok\.com\/@[^/]+\/live/i.test(sender.tab.url || "")) {
      liveTabId = sender.tab.id;
      lastReady = !!msg.ready;
      lastPageUrl = sender.tab.url || null;
      sendHello();
    }
    sendResponse({ ok: true });
    return false;
  }
  if (msg.type === "ttl_popup_status") {
    sendResponse({
      connected: ws?.readyState === WebSocket.OPEN,
      ready: lastReady,
      statusText,
      pageUrl: lastPageUrl,
    });
    return false;
  }
  if (msg.type === "ttl_popup_reconnect") {
    connect(true);
    sendResponse({ ok: true });
    return false;
  }
  return false;
});

connect(true);
