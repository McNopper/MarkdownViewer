/* global WebSocket */
// Throwaway debug 4 (T-016): timing evidence - when does the page load event
// fire vs when does the bridge's event subscription complete?
import { spawn } from "node:child_process";
import http from "node:http";
import { dirname, join } from "node:path";
import { setTimeout as createTimer } from "node:timers";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const REPO = dirname(dirname(fileURLToPath(import.meta.url)));
const EXE = join(REPO, "target", "release", "MarkdownViewer.exe");
const DOC = join(REPO, "fixtures", "basic.md");
const PORT = Number(process.argv[2] ?? 9730);

function getJson(url) {
  return new Promise((resolve, reject) => {
    const req = http.get(url, (res) => {
      let data = "";
      res.on("data", (c) => (data += c));
      res.on("end", () => {
        try { resolve(JSON.parse(data)); } catch (e) { reject(e); }
      });
    });
    req.on("error", reject);
    createTimer(() => { req.destroy(new Error("t")); }, 500);
  });
}

const env = { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` };
const t0 = Date.now();
const child = spawn(EXE, [DOC], { env, stdio: "ignore" });
console.log(`[+0ms] spawn pid=${child.pid}`);

let page = null;
for (let i = 0; i < 3000 && !page; i++) {
  try {
    const list = await getJson(`http://127.0.0.1:${PORT}/json/list`);
    page = list.find((t) => t.type === "page" && t.webSocketDebuggerUrl);
  } catch { /* not up */ }
  if (!page) await delay(5);
}
console.log(`[+${Date.now() - t0}ms] target ${page.url}`);
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => { ws.addEventListener("open", r, { once: true }); });
let id = 1;
const pending = new Map();
ws.addEventListener("message", (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m.result); pending.delete(m.id); return; }
  if (m.method === "Page.loadEventFired") console.log(`[+${Date.now() - t0}ms] Page.loadEventFired`);
  if (m.method === "Page.domContentEventFired") console.log(`[+${Date.now() - t0}ms] Page.domContentEventFired`);
  if (m.method === "Page.frameNavigated" && m.params.frame.parentId === undefined) console.log(`[+${Date.now() - t0}ms] Page.frameNavigated ${m.params.frame.url}`);
  if (m.method === "Page.frameStartedLoading") console.log(`[+${Date.now() - t0}ms] Page.frameStartedLoading`);
  if (m.method === "Network.responseReceived") {
    const url = m.params.response.url;
    if (url.includes("ipc.localhost") && url.includes("event%7Clisten")) {
      console.log(`[+${Date.now() - t0}ms] event|listen RESPONSE ${m.params.response.status} (${m.params.type})`);
    }
    if (url.endsWith("app.js")) console.log(`[+${Date.now() - t0}ms] app.js ${m.params.response.status}`);
  }
  if (m.method === "Runtime.consoleAPICalled" || m.method === "Runtime.exceptionThrown") {
    console.log(`[+${Date.now() - t0}ms]`, m.method, JSON.stringify(m.params).slice(0, 400));
  }
});
const send = (method, params = {}) => new Promise((res) => { const i = id++; pending.set(i, res); ws.send(JSON.stringify({ id: i, method, params })); });
await send("Page.enable");
await send("Runtime.enable");
await send("Network.enable");

await delay(6000);
const r = await send("Runtime.evaluate", {
  expression: `JSON.stringify({mvEmpty: document.getElementById("mv-document").className, h1: document.querySelector("#mv-document h1")?.textContent ?? null})`,
  returnByValue: true,
});
console.log(`[+${Date.now() - t0}ms] final state`, r.result.value);
ws.close();
child.kill();
await delay(300);
process.exit(0);
