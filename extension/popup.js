document.getElementById("version").textContent = chrome.runtime.getManifest().version;
const statusLine = document.getElementById("status");
const reconnect = document.getElementById("reconnect");

async function refresh() {
  try {
    const state = await chrome.runtime.sendMessage({ type: "ttl_popup_status" });
    if (!state) throw new Error();
    statusLine.textContent = state.connected
      ? (state.ready ? "Connected · Live tab ready" : "Connected · Open your TikTok live tab")
      : state.statusText;
    reconnect.disabled = false;
  } catch {
    statusLine.textContent = "Bridge worker unavailable. Reload the extension and retry.";
    reconnect.disabled = false;
  }
}

reconnect.onclick = async () => {
  reconnect.disabled = true;
  statusLine.textContent = "Checking the TTL ADVANCE connection…";
  try {
    await chrome.runtime.sendMessage({ type: "ttl_popup_reconnect" });
  } catch {
    // Refresh reports when the extension worker is unavailable.
  }
  await refresh();
};
setInterval(refresh, 1000);
refresh();
