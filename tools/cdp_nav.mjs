import WebSocket from "ws";

const port = process.env.CDP_PORT || "9222";
const list = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
const page = list.find(t => t.type === "page");
console.log("target:", page?.title, page?.url);
const ws = new WebSocket(page.webSocketDebuggerUrl, { origin: "http://localhost" });
let seq = 1;
const send = (method, params = {}) => ws.send(JSON.stringify({ id: seq++, method, params }));
ws.on("open", () => {
  send("Runtime.enable");
  send("Log.enable");
  send("Page.enable");
  send("Page.navigate", { url: "http://tauri.localhost/" });
  setTimeout(() => {
    send("Runtime.evaluate", {
      expression: `JSON.stringify({
        href: location.href, title: document.title,
        htmlLen: document.documentElement.outerHTML.length,
        head: document.documentElement.outerHTML.slice(0, 500),
        rootLen: (document.getElementById('root')||{}).innerHTML?.length || 0,
        body: (document.body?.innerText||'').slice(0, 200),
        tauri: !!window.__TAURI_INTERNALS__
      })`,
      returnByValue: true,
    });
  }, 2000);
});
ws.on("error", (e) => console.log("WS ERROR:", e.message));
ws.on("close", (c) => console.log("WS CLOSE:", c));
ws.on("message", (raw) => {
  const m = JSON.parse(raw.toString());
  if (m.method === "Runtime.exceptionThrown") console.log("EXCEPTION:", JSON.stringify(m.params.exceptionDetails));
  if (m.method === "Runtime.consoleAPICalled") console.log("CONSOLE:", m.params.type, m.params.args.map(a => a.value ?? a.description).join(" "));
  if (m.method === "Log.entryAdded") console.log("LOG:", m.params.entry.level, m.params.entry.text);
  if (m.result?.result?.value) console.log("EVAL:", m.result.result.value);
  if (m.error) console.log("CDP ERR:", JSON.stringify(m.error));
});
setTimeout(() => { ws.close(); process.exit(0); }, 5000);
