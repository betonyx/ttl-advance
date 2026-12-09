const statusLine = document.getElementById("status");
const reconnect = document.getElementById("reconnect");
let deadline = 0;
let timer;

async function refresh() {
  clearTimeout(timer);
  try {
    const state = await chrome.runtime.sendMessage({type: "ttl_popup_status"});
    if (!state) throw new Error();
    const waiting = !state.connected && deadline > Date.now() && !/Stopped|Waiting for auto/.test(state.statusText);
    reconnect.disabled = waiting;
    reconnect.textContent = waiting ? "Reconnecting…" : "Reconnect";
    if (state.connected) {
      statusLine.textContent = state.ready ? "Connected · Live tab ready" : "Connected · Open your TikTok live tab";
    } else {
      statusLine.textContent = deadline && deadline <= Date.now() ? "Connection timed out. Check TTL ADVANCE and retry." : state.statusText;
    }
    if (!waiting) deadline = 0;
    if (waiting || (state.connected && !state.ready)) timer = setTimeout(refresh, 1000);
  } catch {
    statusLine.textContent = "Bridge worker unavailable. Reload the extension and retry.";
    reconnect.disabled = false;
    reconnect.textContent = "Reconnect";
  }
}

reconnect.onclick = async () => {
  reconnect.disabled = true;
  clearTimeout(timer);
  deadline = Date.now() + 15000;
  statusLine.textContent = "Reconnecting…";
  try {
    await chrome.runtime.sendMessage({type: "ttl_popup_reconnect"});
    timer = setTimeout(refresh, 500);
  } catch {
    await refresh();
  }
};
refresh();
