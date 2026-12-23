const port = process.env.CDP_PORT || "9224";
const ver = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
const ws = new WebSocket(ver.webSocketDebuggerUrl, { origin: `http://127.0.0.1:${port}` });
let seq = 1;
ws.onopen = () => {
  console.log("BROWSER WS OPEN");
  ws.send(JSON.stringify({ id: seq++, method: "Browser.getVersion" }));
  ws.send(JSON.stringify({ id: seq++, method: "Target.getTargets" }));
};
ws.onerror = (e) => console.log("WS ERROR:", e.message || e.type);
ws.onclose = (c) => console.log("WS CLOSE:", c);
ws.onmessage = (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id) console.log("RESP", m.id, JSON.stringify(m.result || m.error).slice(0, 1200));
};
setTimeout(() => { ws.close(); process.exit(0); }, 3000);
