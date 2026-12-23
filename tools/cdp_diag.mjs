const port = process.env.CDP_PORT || "9222";
const origin = process.env.CDP_ORIGIN || `http://127.0.0.1:${port}`;
const list = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
console.log("targets:", list.map(t => ({ type: t.type, title: t.title, url: t.url })));
const page = list.find(t => t.type === "page");
if (!page) { console.log("NO PAGE TARGET"); process.exit(1); }
const ws = new WebSocket(page.webSocketDebuggerUrl, { origin });
let seq = 1;
ws.onopen = () => {
  console.log("WS OPEN", origin);
  ws.send(JSON.stringify({ id: seq++, method: "Runtime.enable" }));
  ws.send(JSON.stringify({ id: seq++, method: "Log.enable" }));
  ws.send(JSON.stringify({ id: seq++, method: "Page.enable" }));
  if (process.env.CDP_NAV) ws.send(JSON.stringify({ id: seq++, method: "Page.navigate", params: { url: process.env.CDP_NAV } }));
  setTimeout(() => ws.send(JSON.stringify({
    id: seq++, method: "Runtime.evaluate",
    params: {
      expression: `JSON.stringify({
        href: location.href, title: document.title,
        htmlLen: document.documentElement.outerHTML.length,
        head: document.documentElement.outerHTML.slice(0, 600),
        rootLen: (document.getElementById('root')||{}).innerHTML?.length || 0,
        body: (document.body?.innerText||'').slice(0, 300),
        scripts: [...document.scripts].map(s=>({src:s.src, type:s.type})),
        tauri: !!window.__TAURI_INTERNALS__
      })`,
      returnByValue: true,
    },
  })), 1500);
};
ws.onerror = (e) => console.log("WS ERROR:", e.message || e.type);
ws.onclose = (c) => console.log("WS CLOSE:", c);
ws.onmessage = (ev) => {
  const m = JSON.parse(ev.data);
  if (m.method === "Runtime.exceptionThrown") console.log("EXCEPTION:", JSON.stringify(m.params.exceptionDetails));
  if (m.method === "Runtime.consoleAPICalled") console.log("CONSOLE:", m.params.type, m.params.args.map(a => a.value ?? a.description).join(" "));
  if (m.method === "Log.entryAdded") console.log("LOG:", m.params.entry.level, m.params.entry.text);
  if (m.method === "Page.frameNavigated") console.log("NAV:", JSON.stringify(m.params.frame?.url));
  if (m.result?.result?.value) console.log("EVAL:", m.result.result.value);
  if (m.error) console.log("ERR:", JSON.stringify(m.error));
};
setTimeout(() => { ws.close(); process.exit(0); }, 4000);
