// TTL ADVANCE — MV3 Background Service Worker
// Connects to 127.0.0.1:<port>/bridge with a 6-attempt reconnect circuit breaker.

const MAX_RECONNECT_ATTEMPTS = 6;
const BRIDGE_PROTOCOL = "ttl-bridge-v1";
const CLIENT_REPLACED = 4001;
let ws = null;
let attempts = 0;
let connectRequest = 0;
let reconnectTimer = null;
let liveTabId = null;
let lastReady = false;
let lastPageUrl = null;
let pairedPath = null;
let statusText = "Idle";

async function loadConfig() {
  const data = await chrome.storage.local.get(["bridgePort", "bridgeToken", "bridgeLivePath"]);
  const port = Number(data.bridgePort);
  return {
    port: Number.isInteger(port) && port > 0 && port <= 65535 ? port : 17846,
    token: data.bridgeToken || "",
    path: data.bridgeLivePath || null,
  };
}

function livePath(url) {
  const match = /^https:\/\/www\.tiktok\.com(\/@[^/]+\/live)\/?(?:[?#]|$)/i.exec(url || "");
  return match?.[1].toLowerCase() || null;
}

function sendJson(socket, message) {
  if (!socket || ws !== socket || socket.readyState !== WebSocket.OPEN) return;
  try {
    socket.send(JSON.stringify(message));
  } catch {
    // The socket can close before the browser delivers its close event.
  }
}

function sendHello(socket = ws) {
  sendJson(socket, { type: "hello", ready: lastReady, page_url: lastPageUrl });
}

function retryConnection(message) {
  attempts += 1;
  if (attempts >= MAX_RECONNECT_ATTEMPTS) {
    statusText = message + " Click Reconnect to retry.";
    return;
  }
  statusText = message + " Retrying…";
  reconnectTimer = setTimeout(() => connect(false), Math.min(2000 * attempts, 10000));
}

async function connect(resetAttempts = false) {
  const request = ++connectRequest;
  if (resetAttempts) attempts = 0;
  if (reconnectTimer !== null) {
    clearTimeout(reconnectTimer);
    reconnectTimer = null;
  }
  let config;
  try {
    config = await loadConfig();
  } catch {
    if (request === connectRequest) statusText = "Could not read extension settings. Click Reconnect.";
    return;
  }
  if (request !== connectRequest) return;
  const { port, token, path } = config;
  const previous = ws;
  ws = null;
  previous?.close();
  if (pairedPath !== path) {
    pairedPath = path;
    liveTabId = null;
    lastPageUrl = null;
    lastReady = false;
  }
  if (!/^[a-f0-9]{64}$/i.test(token)) {
    statusText = "Waiting for auto-pairing from TTL ADVANCE";
    return;
  }
  statusText = "Checking the TTL ADVANCE connection…";
  let response;
  try {
    response = await fetch("http://127.0.0.1:" + port + "/bridge/status", {
      headers: { Authorization: "Bearer " + token },
      cache: "no-store",
      redirect: "error",
      signal: AbortSignal.timeout(2500),
    });
  } catch {
    if (request === connectRequest) retryConnection("TTL ADVANCE is offline or unreachable.");
    return;
  }
  if (request !== connectRequest) return;
  if (response.status === 401) {
    statusText = "Pairing expired. In TTL ADVANCE, click Open Live Tab again.";
    return;
  }
  if (response.status !== 204) {
    statusText = "Browser bridge version mismatch. Open the updated TTL ADVANCE app and pair again.";
    return;
  }
  statusText = "Connecting to TTL ADVANCE…";
  const socket = new WebSocket("ws://127.0.0.1:" + port + "/bridge", [BRIDGE_PROTOCOL, "ttl-auth." + token]);

  ws = socket;
  socket.onopen = () => {
    if (ws !== socket) return;
    attempts = 0;
    statusText = "Connected";
    sendHello(socket);
  };

  socket.onmessage = (ev) => {
    if (ws !== socket) return;
    let msg;
    try {
      msg = JSON.parse(ev.data);
    } catch {
      return;
    }
    if (msg.type === "ping") {
      sendJson(socket, { type: "pong" });
      return;
    }
    if (msg.type === "send_chat" || msg.type === "mod_action") {
      forwardToLiveTab(msg, socket).catch((err) => {
        replyResult(socket, msg.id, false, err.message || "Could not reach the live tab", false);
      });
    }
  };

  socket.onclose = (event) => {
    if (ws !== socket || request !== connectRequest) return;
    ws = null;
    if (event.code === CLIENT_REPLACED) {
      statusText = "Another browser took over the bridge. Click Reconnect to use this browser.";
      return;
    }
    retryConnection("The TTL ADVANCE bridge disconnected.");
  };

  socket.onerror = () => {
    // handled by onclose
  };
}

async function forwardToLiveTab(msg, socket) {
  const tabs = await chrome.tabs.query({ url: "https://www.tiktok.com/*/live*" });
  const matching = tabs.filter((tab) => {
    const path = livePath(tab.url);
    return path && (!pairedPath || path === pairedPath);
  });
  const tab = matching.length === 1
    ? matching[0]
    : pairedPath && matching.find((entry) => entry.id === liveTabId);
  if (tab?.id == null) {
    const error = matching.length
      ? "Multiple TikTok Live tabs are open. Pair TTL ADVANCE with the intended room."
      : "The paired TikTok Live tab is closed";
    replyResult(socket, msg.id, false, error, false);
    return;
  }
  if (ws !== socket || socket.readyState !== WebSocket.OPEN) return;
  const response = await chrome.tabs.sendMessage(tab.id, msg);
  replyResult(socket, msg.id, !!response?.ok,
    response?.error || (response ? null : "No response from the paired live tab"),
    !!response?.safety_blocked);
}

function replyResult(socket, id, ok, error, safety_blocked) {
  sendJson(socket, { type: "action_result", id, ok, error, safety_blocked });
}

function clearLiveTab(tabId) {
  if (tabId !== liveTabId) return;
  liveTabId = null;
  lastReady = false;
  lastPageUrl = null;
  sendHello();
}

chrome.tabs.onRemoved.addListener(clearLiveTab);
chrome.tabs.onUpdated.addListener((tabId, change) => {
  if (change.url && livePath(change.url) !== livePath(lastPageUrl)) clearLiveTab(tabId);
});

chrome.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  if (msg.type === "ttl_config_updated") {
    connect(true);
    sendResponse({ ok: true });
    return false;
  }
  if (msg.type === "ttl_tab_ready") {
    const path = livePath(sender.tab?.url);
    if (sender.tab?.id != null && path && (!pairedPath || path === pairedPath) &&
        (msg.ready || sender.tab.id === liveTabId)) {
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
