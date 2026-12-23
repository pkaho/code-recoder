const port = process.env.CDP_PORT || "9229";
const list = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
const page = list.find(t => t.type === "page");
const ws = new WebSocket(page.webSocketDebuggerUrl, { origin: `http://127.0.0.1:${port}` });
let seq = 1;
const pending = new Map();
const send = (method, params = {}) => new Promise((resolve, reject) => {
  const id = seq++;
  pending.set(id, { resolve, reject });
  ws.send(JSON.stringify({ id, method, params }));
});
ws.onmessage = (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) {
    const p = pending.get(m.id);
    pending.delete(m.id);
    if (m.error) p.reject(new Error(JSON.stringify(m.error)));
    else p.resolve(m.result);
  }
};
await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
await send("Runtime.enable");
const evalJs = async (expression) => {
  const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(JSON.stringify(r.exceptionDetails));
  return r.result.value;
};

const out = {};
out.page = await evalJs(`location.href + ' | ' + document.title`);
out.bootstrap = await evalJs(`window.__TAURI_INTERNALS__.invoke('bootstrap').then(d => ({db:d.db_path, theme:d.theme, author:d.author, stats:d.stats}))`);
out.preview = await evalJs(`window.__TAURI_INTERNALS__.invoke('preview_input', {text:'甲\\t1234567\\n1234568', author:'兜底'}).then(r => ({mode:r.mode, count:r.items.length, first:r.items[0], underscores:r.underscore_fixed}))`);
out.copy = await evalJs(`window.__TAURI_INTERNALS__.invoke('copy_codes', {ids:null, filter:{scope:'待下载',keyword:'',author:'全部作者',sort_col:'created',sort_dir:'desc'}, separator:'换行', withAuthor:false, markDone:false}).then(r => ({count:r.count, marked:r.marked, text:r.text.slice(0,40)}))`);
out.windowFit = await evalJs(`({innerW:window.innerWidth, innerH:window.innerHeight, scrollW:document.documentElement.scrollWidth, scrollH:document.documentElement.scrollHeight})`);
// 通过真实 UI 点击切换深色主题（包含前端 applyTheme + 后端 set_theme）
out.themeDark = await evalJs(`(() => { const btns=[...document.querySelectorAll('button')]; const t=btns.find(b=>b.textContent.includes('Gruvbox 浅色')); if(!t) return 'theme button not found'; t.click(); return 'opened'; })()`);
await new Promise(r => setTimeout(r, 200));
out.themePick = await evalJs(`(() => { const b=[...document.querySelectorAll('button.theme-opt')].find(x=>x.textContent.includes('深色') && x.textContent.includes('Nord')); if(!b) return 'dark option not found'; b.click(); return b.textContent.trim(); })()`);
await new Promise(r => setTimeout(r, 300));
out.themeAfter = await evalJs(`(async()=>{ const d=await window.__TAURI_INTERNALS__.invoke('bootstrap'); return {attr:document.documentElement.getAttribute('data-theme'), mode:document.documentElement.getAttribute('data-mode'), configTheme:d.theme}; })()`);
console.log(JSON.stringify(out, null, 2));
ws.close();
process.exit(0);
