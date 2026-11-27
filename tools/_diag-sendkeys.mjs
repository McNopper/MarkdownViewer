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

console.log(`attached at +0; polling find-hidden for 8 s (Ctrl+F arrives from the PS side around t+0..2s)`);
for (let i = 0; i < 80; i++) {
  const hidden = await evaluate("document.getElementById('mv-find').hidden");
  console.log(`t=+${i * 100}ms find.hidden=${hidden}`);
  if (hidden === false && i > 3) { console.log("FIND BAR OPENED - synthetic keystroke reached the page"); break; }
  await delay(100);
}
ws.close();
process.exit(0);
