/* global WebSocket */
// One-off probe companion (T-016): watch #mv-find visibility over CDP while
// a synthetic Ctrl+F is being sent by tools/_diag-sendkeys.ps1.
import http from "node:http";
import { setTimeout as delay } from "node:timers/promises";

const PORT = 9790;

function getJson(url, timeoutMs = 1000) {
  return new Promise((resolve, reject) => {
    const req = http.get(url, (res) => {
      let data = "";
      res.on("data", (c) => (data += c));
      res.on("end", () => {
        try { resolve(JSON.parse(data)); } catch (error) { reject(error); }
      });
    });
    req.on("error", reject);
    req.setTimeout(timeoutMs, () => req.destroy(new Error("t")));
  });
}

let target = null;
const deadline = Date.now() + 15000;
while (!target && Date.now() < deadline) {
  try {
    const list = await getJson(`http://127.0.0.1:${PORT}/json/list`);
    target = list.find((entry) => entry.type === "page" && entry.webSocketDebuggerUrl) ?? null;
  } catch { /* not up yet */ }
  if (!target) await delay(50);
}
if (!target) { console.log("no CDP target"); process.exit(1); }

const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => { ws.addEventListener("open", resolve, { once: true }); ws.addEventListener("error", reject, { once: true }); });
let id = 1;
const pending = new Map();
ws.addEventListener("message", (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) { pending.get(message.id)(message.result); pending.delete(message.id); }
});
const evaluate = async (expression) => {
  const response = await new Promise((resolve) => { const i = id++; pending.set(i, resolve); ws.send(JSON.stringify({ id: i, method: "Runtime.evaluate", params: { expression, returnByValue: true } })); });
  return response.result.value;
};

// T-023 extension (disclosed on the ticket): `node tools/_diag-sendkeys.mjs keydown`
// watches REAL keydown delivery into the page instead of the find-bar state.
// Capture-only - the listener lives in this throwaway CDP session, never in the
// shipped frontend (design keeps the page free of any Ctrl+O handler).
if (process.argv[2] === "keydown") {
  const installed = await evaluate(`(() => {
    window.__mvKeyProbe = [];
    window.addEventListener("keydown", (event) => {
      window.__mvKeyProbe.push({ key: event.key, ctrl: event.ctrlKey, alt: event.altKey });
    }, true);
    return true;
  })()`);
  console.log(`keydown listener installed (ok=${installed}) at ${new Date().toISOString()}; polling 20 s - chords arrive from the PS side`);
  let last = "";
  for (let i = 0; i < 200; i++) {
    // Self-healing read: if the page context was replaced after install
    // (navigation during startup), re-install before reading, so the poll
    // always reports the CURRENT context's keydowns.
    const events = await evaluate(`(() => {
      if (!window.__mvKeyProbe) {
        window.__mvKeyProbe = [];
        window.addEventListener("keydown", (event) => {
          window.__mvKeyProbe.push({ key: event.key, ctrl: event.ctrlKey, alt: event.altKey });
        }, true);
      }
      return JSON.stringify(window.__mvKeyProbe);
    })()`);
    if (events !== last) { console.log(`t=+${i * 100}ms at=${new Date().toISOString()} keydowns=${events}`); last = events; }
    await delay(100);
  }
  console.log(`keydown probe done; final=${last}`);
  ws.close();
  process.exit(0);
}

console.log(`attached at +0; polling find-hidden for 8 s (Ctrl+F arrives from the PS side around t+0..2s)`);
for (let i = 0; i < 80; i++) {
  const hidden = await evaluate("document.getElementById('mv-find').hidden");
  console.log(`t=+${i * 100}ms find.hidden=${hidden}`);
  if (hidden === false && i > 3) { console.log("FIND BAR OPENED - synthetic keystroke reached the page"); break; }
  await delay(100);
}
ws.close();
process.exit(0);
