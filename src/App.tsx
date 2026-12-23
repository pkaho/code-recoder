import React, { useCallback, useEffect, useRef, useState } from "react";
import {
  Check, ChevronDown, Copy, Database, Download, FolderOpen,
  History, Keyboard, Layers, Palette, Pencil,
  Search, Sparkles, Trash2, Undo2, Upload, UserRound, Users, X, ClipboardList,
  ShieldCheck, FileDown, Clock, Archive,
} from "lucide-react";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { api } from "./api";
import { applyTheme, THEMES, THEME_GROUPS } from "./themes";
import type {
  Filter, HistoryEntry, InitData, LastCopy, PreviewResult,
  QueryResult, SimilarHit, WorkRow,
} from "./types";
import { SCOPES, SEPARATORS } from "./types";
import {
  AuthorManagerDialog, BackfillDialog, BackupDialog, CollaboratorsDialog,
  ConfirmDialog, EditWorkDialog, HistoryDialog, ImportDialog, LastCopyDialog,
  PreviewRows, ReplaceAuthorsDialog, ShortcutsDialog,
} from "./components/Dialogs";

type Kind = "ok" | "warn" | "bad" | "muted";
interface Toast { id: number; text: string; kind: Kind; action?: { label: string; fn: () => void } }
type ModalState =
  | { type: "confirm"; title: string; message: React.ReactNode; confirmText?: string; danger?: boolean; onConfirm: () => void | Promise<void> }
  | { type: "similar"; similar: SimilarHit[]; retry: () => void }
  | { type: "edit"; row: WorkRow }
  | { type: "replaceAuthors"; ids: number[]; initial: string }
  | { type: "collaborators"; row: WorkRow }
  | { type: "authorManager" }
  | { type: "backfill" }
  | { type: "import"; path: string }
  | { type: "backup" }
  | { type: "lastCopy"; data: LastCopy }
  | { type: "history"; items: HistoryEntry[] }
  | { type: "shortcuts" };

const DEFAULT_FILTER: Filter = {
  keyword: "", author: "", scope: "待下载", sort_col: "created", sort_dir: "desc",
};
const EMPTY_QUERY: QueryResult = {
  rows: [], stats: { total: 0, pending: 0, done: 0, authors: 0 },
  authors: [], filter_subtotal: 0, author_subtotal: 0,
};

function shortTime(s: string | null) {
  if (!s || s.length < 16) return s ?? "";
  return s.slice(5, 16);
}

export default function App() {
  const [init, setInit] = useState<InitData | null>(null);
  const [filter, setFilter] = useState<Filter>(DEFAULT_FILTER);
  const [q, setQ] = useState<QueryResult>(EMPTY_QUERY);
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [anchorId, setAnchorId] = useState<number | null>(null);
  const [authorBox, setAuthorBox] = useState("");
  const [codeText, setCodeText] = useState("");
  const [preview, setPreview] = useState<PreviewResult | null>(null);
  const [copyMark, setCopyMark] = useState(true);
  const [separator, setSeparator] = useState<string>("换行");
  const [withAuthor, setWithAuthor] = useState(false);
  const [theme, setTheme] = useState("nord-light");
  const [undoLabel, setUndoLabel] = useState<string | null>(null);
  const [status, setStatus] = useState<{ text: string; kind: Kind }>({ text: "就绪", kind: "muted" });
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [modal, setModal] = useState<ModalState | null>(null);
  const [menu, setMenu] = useState<string | null>(null);
  const [ctx, setCtx] = useState<{ x: number; y: number; row: WorkRow } | null>(null);
  const [authorDrop, setAuthorDrop] = useState(false);
  const [loading, setLoading] = useState(true);

  const keywordRef = useRef<HTMLInputElement>(null);
  const authorFilterRef = useRef<HTMLInputElement>(null);
  const entryAuthorRef = useRef<HTMLInputElement>(null);
  const codeRef = useRef<HTMLTextAreaElement>(null);
  const tableRef = useRef<HTMLDivElement>(null);
  const toastSeq = useRef(0);

  const notify = useCallback((text: string, kind: Kind = "ok", action?: Toast["action"]) => {
    setStatus({ text, kind });
    const id = ++toastSeq.current;
    setToasts((prev) => [...prev.slice(-3), { id, text, kind, action }]);
    setTimeout(() => setToasts((prev) => prev.filter((t) => t.id !== id)), action ? 7000 : 4500);
  }, []);

  const err = useCallback((e: unknown, fallback = "操作失败") => {
    const msg = e instanceof Error ? e.message : String(e || fallback);
    notify(msg, "bad");
  }, [notify]);

  const refresh = useCallback(async (locateIds?: number[]) => {
    const res = await api.queryWorks(filter);
    setQ(res);
    setSelected((prev) => new Set([...prev].filter((id) => res.rows.some((r) => r.id === id))));
    setUndoLabel(await api.undoLabel());
    if (locateIds && locateIds.length > 0) {
      const top = res.rows.find((r) => locateIds.includes(r.id));
      if (top) {
        setSelected(new Set([top.id]));
        setAnchorId(top.id);
        requestAnimationFrame(() => {
          document.getElementById(`row-${top.id}`)?.scrollIntoView({ block: "center" });
        });
      }
    }
    return res;
  }, [filter]);

  // 启动
  useEffect(() => {
    void api.bootstrap().then((data) => {
      setInit(data);
      setAuthorBox(data.author);
      setTheme(data.theme);
      applyTheme(data.theme);
      setLoading(false);
      return refresh();
    }).catch((e) => { void api.logError(String(e)); err(e, "启动失败"); setLoading(false); });
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  // 筛选防抖 150ms
  useEffect(() => {
    if (loading) return;
    const t = setTimeout(() => { void refresh().catch(err); }, 150);
    return () => clearTimeout(t);
  }, [filter, loading, refresh, err]);

  // 查重预览防抖 120ms
  useEffect(() => {
    const t = setTimeout(() => {
      void api.previewInput(codeText, authorBox).then(setPreview).catch(() => undefined);
    }, 120);
    return () => clearTimeout(t);
  }, [codeText, authorBox]);

  // 全局未捕获异常
  useEffect(() => {
    const onErr = (e: ErrorEvent) => { void api.logError(`前端异常：${e.message}`); notify(`发生异常：${e.message}`, "bad"); };
    const onRej = (e: PromiseRejectionEvent) => {
      const m = String(e.reason);
      void api.logError(`未处理 Promise：${m}`); notify(`发生异常：${m}`, "bad");
    };
    window.addEventListener("error", onErr);
    window.addEventListener("unhandledrejection", onRej);
    return () => { window.removeEventListener("error", onErr); window.removeEventListener("unhandledrejection", onRej); };
  }, [notify]);

  const closeMenus = useCallback(() => { setMenu(null); setCtx(null); setAuthorDrop(false); }, []);
  useEffect(() => {
    const h = () => closeMenus();
    window.addEventListener("click", h);
    return () => window.removeEventListener("click", h);
  }, [closeMenus]);

  // ------------------------------------------------------------------
  // Actions
  // ------------------------------------------------------------------
  const doUndo = useCallback(async () => {
    try {
      const res = await api.undo();
      notify(res.message, "ok");
      await refresh();
    } catch (e) { err(e); }
  }, [notify, err, refresh]);

  const doWrite = useCallback(async (allowSimilar = false) => {
    if (!codeText.trim()) return;
    try {
      const res = await api.writeInput(codeText, authorBox, allowSimilar);
      if (res.needs_similar_confirm) {
        setModal({ type: "similar", similar: res.similar, retry: () => void doWrite(true) });
        return;
      }
      if (res.written === 0) {
        notify(`没有新代码可写入${res.skipped ? `，跳过 ${res.skipped} 条已存在` : ""}`, "warn");
        return;
      }
      setCodeText("");
      setPreview(null);
      if (res.new_author_box !== null) {
        setAuthorBox(res.new_author_box);
        void api.setConfigAuthor(res.new_author_box);
      }
      let text = res.status_text;
      if (res.underscore_fixed > 0) text += ` · 已规范 ${res.underscore_fixed} 条下划线`;
      notify(text, "ok", { label: "撤销", fn: () => void doUndo() });
      await refresh(res.ids);
      codeRef.current?.focus();
    } catch (e) { err(e, "写入失败"); }
  }, [codeText, authorBox, notify, err, refresh, doUndo]);

  const doCopy = useCallback(async (all: boolean, markOverride?: boolean) => {
    const ids = all ? q.rows.map((r) => r.id) : [...selected];
    if (ids.length === 0) { notify(all ? "当前页没有可复制的作品" : "请先选中要复制的作品", "warn"); return; }
    const mark = markOverride ?? copyMark;
    try {
      const res = await api.copyCodes(ids, null, separator, withAuthor, mark);
      notify(`已复制 ${res.count} 条${mark ? "并标记已下载" : "（未标记）"}`, "ok", {
        label: "核对清单",
        fn: () => { void api.getLastCopy().then((d) => { if (d) setModal({ type: "lastCopy", data: d }); }); },
      });
      if (res.marked > 0) await refresh();
    } catch (e) { err(e, "复制失败"); }
  }, [selected, q.rows, copyMark, separator, withAuthor, notify, err, refresh]);

  const doToggleDone = useCallback(async (ids: number[], done: boolean) => {
    if (ids.length === 0) return;
    try {
      const updated = await api.toggleDone(ids, done);
      const map = new Map(updated.map((r) => [r.id, r]));
      // 增量更新，不重建整表
      setQ((prev) => {
        let rows = prev.rows.map((r) => map.get(r.id) ?? r);
        if (filter.scope === "待下载" && done) rows = rows.filter((r) => !r.done);
        if (filter.scope === "已下载" && !done) rows = rows.filter((r) => r.done);
        const pending = prev.stats.pending + (done ? -updated.length : updated.length);
        return { ...prev, rows, stats: { ...prev.stats, pending, done: prev.stats.total - pending }, filter_subtotal: rows.length };
      });
      const hide = (filter.scope === "待下载" && done) || (filter.scope === "已下载" && !done);
      if (hide) setSelected((prev) => new Set([...prev].filter((id) => !map.has(id))));
      void api.undoLabel().then(setUndoLabel);
    } catch (e) { err(e); }
  }, [filter.scope, err]);

  const doAnon = useCallback(async () => {
    try {
      const next = await api.nextAnonymous();
      setAuthorBox(next);
      void api.setConfigAuthor(next);
      setStatus({ text: `已分配 ${next}`, kind: "ok" });
      entryAuthorRef.current?.focus();
      entryAuthorRef.current?.select();
    } catch (e) { err(e); }
  }, [err]);

  const doDelete = useCallback(async () => {
    const ids = [...selected];
    if (ids.length === 0) { notify("请先选中要删除的作品", "warn"); return; }
    setModal({
      type: "confirm", title: "删除所选作品", danger: true, confirmText: "删除",
      message: <>将删除 <strong>{ids.length}</strong> 条作品。删除前会自动整库备份，之后可用 <span className="kbd">Ctrl+Z</span> 撤销；删掉的代码可重新录入。</>,
      onConfirm: async () => {
        setModal(null);
        try {
          const n = await api.deleteWorks(ids);
          notify(`已删除 ${n} 条（已自动备份，可撤销）`, "ok", { label: "撤销", fn: () => void doUndo() });
          await refresh();
        } catch (e) { err(e); }
      },
    });
  }, [selected, notify, err, refresh, doUndo]);

  const startEdit = useCallback(() => {
    if (selected.size !== 1) { notify("请选中一条作品进行修改", "warn"); return; }
    const row = q.rows.find((r) => selected.has(r.id));
    if (row) setModal({ type: "edit", row });
  }, [selected, q.rows, notify]);

  const startReplaceAuthors = useCallback(() => {
    if (selected.size === 0) { notify("请先选中作品", "warn"); return; }
    const rows = q.rows.filter((r) => selected.has(r.id));
    setModal({ type: "replaceAuthors", ids: rows.map((r) => r.id), initial: rows.length === 1 ? rows[0].author : "" });
  }, [selected, q.rows, notify]);

  const startCollaborators = useCallback(() => {
    if (selected.size !== 1) { notify("合作者管理需要选中一条作品", "warn"); return; }
    const row = q.rows.find((r) => selected.has(r.id));
    if (row) setModal({ type: "collaborators", row });
  }, [selected, q.rows, notify]);

  const doExport = useCallback(async (scope: "pending" | "all") => {
    try {
      const path = await saveDialog({
        defaultPath: scope === "pending" ? "待下载清单.txt" : "全部作品清单.txt",
        filters: [{ name: "文本清单", extensions: ["txt"] }],
      });
      if (!path) return;
      const n = await api.exportWorks(scope, path);
      notify(`已导出 ${n} 条 → ${path.split(/[\\/]/).pop()}`, "ok");
    } catch (e) { err(e, "导出失败"); }
  }, [notify, err]);

  const doImport = useCallback(async () => {
    try {
      const path = await openDialog({ multiple: false, filters: [{ name: "文本清单", extensions: ["txt"] }] });
      if (!path) return;
      setModal({ type: "import", path });
    } catch (e) { err(e, "选择文件失败"); }
  }, [err]);

  const switchTheme = useCallback(async (next: string) => {
    setTheme(next);
    applyTheme(next);
    try { await api.setTheme(next); } catch (e) { err(e); }
  }, [err]);

  const switchDatabase = useCallback(async (path: string) => {
    try {
      const data = await api.switchDb(path);
      setInit(data);
      setAuthorBox(data.author);
      setTheme(data.theme);
      applyTheme(data.theme);
      setSelected(new Set());
      setCodeText("");
      setPreview(null);
      setModal(null);
      notify(`已切换数据库：${data.db_path.split(/[\\/]/).pop()}`, "ok");
      await refresh();
    } catch (e) { err(e, "切换数据库失败"); }
  }, [notify, err, refresh]);

  // ------------------------------------------------------------------
  // Keyboard shortcuts (FR-16)
  // ------------------------------------------------------------------
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (modal) return;
      const t = e.target as HTMLElement | null;
      const inInput = !!t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable);
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();

      if (mod && e.shiftKey && k === "n") { e.preventDefault(); void doAnon(); return; }
      if (mod && e.shiftKey && k === "z") { e.preventDefault(); void doUndo(); return; }
      if (mod && e.key === "Enter" && t === codeRef.current) { e.preventDefault(); void doWrite(); return; }
      if (mod && k === "k") { e.preventDefault(); keywordRef.current?.focus(); keywordRef.current?.select(); return; }
      if (mod && k === "n") { e.preventDefault(); entryAuthorRef.current?.focus(); entryAuthorRef.current?.select(); return; }
      if (mod && k === "z" && !inInput) { e.preventDefault(); void doUndo(); return; }
      if (mod && k === "c" && !inInput) {
        e.preventDefault();
        void doCopy(false, !e.shiftKey ? undefined : false);
        return;
      }
      if (mod && k === "a" && !inInput) {
        e.preventDefault();
        setSelected(new Set(q.rows.map((r) => r.id)));
        return;
      }
      if (!inInput && !mod) {
        if (e.key === " " && selected.size > 0) {
          e.preventDefault();
          const rows = q.rows.filter((r) => selected.has(r.id));
          const nextDone = !(rows.length > 0 && rows.every((r) => r.done));
          void doToggleDone([...selected], nextDone);
          return;
        }
        if (e.key === "F2") { e.preventDefault(); startReplaceAuthors(); return; }
        if (e.key === "F3") { e.preventDefault(); startCollaborators(); return; }
        if (e.key === "F4") { e.preventDefault(); startEdit(); return; }
        if (e.key === "Delete") { e.preventDefault(); void doDelete(); return; }
      }
      if (inInput && (t === keywordRef.current || t === authorFilterRef.current)) {
        if (e.key === "Escape") {
          e.preventDefault();
          setFilter((f) => ({ ...f, keyword: "", author: "" }));
          return;
        }
        if (e.key === "Enter") {
          e.preventDefault();
          setSelected(new Set(q.rows.map((r) => r.id)));
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [modal, doAnon, doUndo, doWrite, doCopy, doToggleDone, startReplaceAuthors, startCollaborators, startEdit, doDelete, q.rows, selected]);

  // ------------------------------------------------------------------
  // Selection
  // ------------------------------------------------------------------
  const rowClick = (e: React.MouseEvent, row: WorkRow, idx: number) => {
    if (e.ctrlKey || e.metaKey) {
      setSelected((prev) => { const n = new Set(prev); if (n.has(row.id)) n.delete(row.id); else n.add(row.id); return n; });
      setAnchorId(row.id);
    } else if (e.shiftKey && anchorId !== null) {
      const a = q.rows.findIndex((r) => r.id === anchorId);
      if (a >= 0) {
        const [s, t] = [Math.min(a, idx), Math.max(a, idx)];
        setSelected(new Set(q.rows.slice(s, t + 1).map((r) => r.id)));
      }
    } else {
      setSelected(new Set([row.id]));
      setAnchorId(row.id);
    }
  };

  const toggleSort = (col: Filter["sort_col"]) => {
    setFilter((f) => {
      if (f.sort_col === col) return { ...f, sort_dir: f.sort_dir === "asc" ? "desc" : "asc" };
      return { ...f, sort_col: col, sort_dir: col === "created" ? "desc" : "asc" };
    });
  };
  const arrow = (col: Filter["sort_col"]) =>
    filter.sort_col !== col ? "⇅" : filter.sort_dir === "asc" ? "↑" : "↓";

  const scopeCount = (scope: string) => {
    switch (scope) {
      case "待下载": return q.stats.pending;
      case "已下载": return q.stats.done;
      case "全部": return q.stats.total;
      case "今天录入":
      case "最近7天录入":
      case "最近标记": return null;
      default: return null;
    }
  };

  const contextItems: { sep?: boolean; label?: string; icon?: React.ReactNode; fn?: () => void; danger?: boolean }[] = ctx ? [
    { label: "复制代码并标记", icon: <Copy size={14} />, fn: () => void doCopy(false, true) },
    { label: "仅复制（不标记）", icon: <Copy size={14} />, fn: () => void doCopy(false, false) },
    { label: "复制本页", icon: <Layers size={14} />, fn: () => void doCopy(true) },
    { label: "sep" },
    { label: "修改代码 / 作者", icon: <Pencil size={14} />, fn: startEdit },
    { label: "改作者… (F2)", icon: <Users size={14} />, fn: startReplaceAuthors },
    { label: "合作者… (F3)", icon: <UserRound size={14} />, fn: startCollaborators },
    { label: "把作者填到录入框", icon: <UserRound size={14} />, fn: () => { setAuthorBox(ctx.row.author); void api.setConfigAuthor(ctx.row.author); } },
    { label: "sep" },
    { label: ctx.row.done ? "恢复为待下载" : "标记为已下载", icon: <Check size={14} />, fn: () => void doToggleDone([...selected], !ctx.row.done) },
    { label: undoLabel ? `${undoLabel} (Ctrl+Z)` : "撤销上一步", icon: <Undo2 size={14} />, fn: () => void doUndo() },
    { label: "删除记录", icon: <Trash2 size={14} />, fn: () => void doDelete(), danger: true },
  ] : [];

  const filteredAuthors = q.authors.filter((a) =>
    !filter.author.trim() || a.author.toLowerCase().includes(filter.author.trim().toLowerCase())
  ).slice(0, 30);

  const previewStats = preview
    ? { writable: preview.writable, existing: preview.existing, similar: preview.similar.length }
    : { writable: 0, existing: 0, similar: 0 };

  const closeModal = () => setModal(null);

  return (
    <div className="app" onClick={() => { if (menu) setMenu(null); }}>
      {/* ---------------- Top bar ---------------- */}
      <header className="topbar">
        <div className="brand"><span className="brand-mark"><Sparkles size={15} /></span>作品代码登记</div>
        <div className="popover-anchor" onClick={(e) => e.stopPropagation()}>
          <button className="db-pill" onClick={() => setMenu(menu === "db" ? null : "db")} title={init?.db_path ?? ""}>
            <Database size={13} style={{ flex: "none", color: "var(--text-muted)" }} />
            <span className="path"><span>{init?.db_path.split(/[\\/]/).pop() ?? "works.db"}</span></span>
            <ChevronDown size={12} />
          </button>
          {menu === "db" && <div className="popover wide left">
            <div className="menu-title">当前数据库</div>
            <div style={{ padding: "0 9px 6px", fontSize: 11, color: "var(--text-muted)", wordBreak: "break-all" }}>{init?.db_path}</div>
            <div className="menu-sep" />
            <button className="menu-item" onClick={() => { setMenu(null); void (async () => {
              const p = await openDialog({ multiple: false, filters: [{ name: "SQLite 数据库", extensions: ["db", "sqlite", "sqlite3"] }] });
              if (p) await switchDatabase(p);
            })(); }}><Database size={14} className="mi-icon" /><span className="mi-label">换个库…</span></button>
            <button className="menu-item" onClick={() => { setMenu(null); if (init) void revealItemInDir(init.db_path); }}>
              <FolderOpen size={14} className="mi-icon" /><span className="mi-label">打开数据库所在目录</span>
            </button>
            {(init?.recent_dbs.length ?? 0) > 0 && <>
              <div className="menu-sep" /><div className="menu-title">最近使用的库</div>
              {init!.recent_dbs.map((p) => (
                <button className="menu-item" key={p} onClick={() => { setMenu(null); void switchDatabase(p); }}>
                  <Clock size={14} className="mi-icon" /><span className="mi-label" title={p}>{p.split(/[\\/]/).pop()}</span>
                </button>
              ))}
            </>}
          </div>}
        </div>
        <div className="spacer" />
        <div className="top-actions">
          <div className="popover-anchor" onClick={(e) => e.stopPropagation()}>
            <button className="btn" onClick={() => setMenu(menu === "theme" ? null : "theme")}>
              <Palette size={14} /> {THEMES[theme]?.label ?? theme} <ChevronDown size={12} />
            </button>
            {menu === "theme" && <div className="popover wide">
              {THEME_GROUPS.map((g) => <React.Fragment key={g.name}>
                <div className="menu-title">{g.name}</div>
                <div className="theme-grid">
                  {g.list.map((k) => (
                    <button className={`theme-opt${theme === k ? " active" : ""}`} key={k} onClick={() => { void switchTheme(k); setMenu(null); }}>
                      <span className="theme-dot" style={{ background: THEMES[k].tokens.bgSurface, boxShadow: `inset 0 0 0 3px ${THEMES[k].tokens.accent}` }} />
                      {THEMES[k].label}
                    </button>
                  ))}
                </div>
              </React.Fragment>)}
            </div>}
          </div>
          <button className="btn btn-outline" onClick={() => void doExport("pending")}><Download size={14} /> 导出待下载</button>
          <div className="popover-anchor" onClick={(e) => e.stopPropagation()}>
            <button className="btn btn-outline" onClick={() => setMenu(menu === "data" ? null : "data")}>
              数据 <ChevronDown size={12} />
            </button>
            {menu === "data" && <div className="popover">
              <button className="menu-item" onClick={() => { setMenu(null); void doImport(); }}><Upload size={14} className="mi-icon" /><span className="mi-label">导入清单…</span></button>
              <button className="menu-item" onClick={() => { setMenu(null); void doExport("all"); }}><FileDown size={14} className="mi-icon" /><span className="mi-label">导出全部…</span></button>
              <div className="menu-sep" />
              <button className="menu-item" onClick={() => { setMenu(null); void doAnon(); }}><Sparkles size={14} className="mi-icon" /><span className="mi-label">分配匿名号</span><span className="kbd">Ctrl+Shift+N</span></button>
              <button className="menu-item" onClick={() => { setMenu(null); setModal({ type: "authorManager" }); }}><Users size={14} className="mi-icon" /><span className="mi-label">作者管理…</span></button>
              <button className="menu-item" onClick={() => { setMenu(null); setModal({ type: "backfill" }); }}><UserRound size={14} className="mi-icon" /><span className="mi-label">回填未标注作者…</span></button>
              <div className="menu-sep" />
              <button className="menu-item" onClick={() => { setMenu(null); setModal({ type: "backup" }); }}><Archive size={14} className="mi-icon" /><span className="mi-label">备份 / 恢复…</span></button>
              <button className="menu-item" onClick={() => { setMenu(null); void (async () => {
                const p = await openDialog({ multiple: false, filters: [{ name: "SQLite 数据库", extensions: ["db", "sqlite", "sqlite3"] }] });
                if (p) await switchDatabase(p);
              })(); }}><Database size={14} className="mi-icon" /><span className="mi-label">从文件选库…</span></button>
            </div>}
          </div>
          <button className="btn btn-icon btn-outline" title="打开目录" onClick={() => { if (init) void revealItemInDir(init.db_path); }}>
            <FolderOpen size={14} />
          </button>
        </div>
      </header>

      {/* ---------------- Workspace ---------------- */}
      <div className="workspace">
        {/* Left: list */}
        <main className="list-pane">
          <div className="filter-row">
            <div className="field">
              <span className="f-icon"><Search size={14} /></span>
              <input ref={keywordRef} className="input" placeholder="搜索代码或作者…" title="Ctrl+K 聚焦筛选框" value={filter.keyword}
                onChange={(e) => setFilter((f) => ({ ...f, keyword: e.target.value }))} />
            </div>
            <div className="popover-anchor" style={{ position: "relative" }} onClick={(e) => e.stopPropagation()}>
              <div className="field">
                <span className="f-icon"><UserRound size={14} /></span>
                <input ref={authorFilterRef} className="input" placeholder="全部作者（可输入部分名）" value={filter.author}
                  onFocus={() => setAuthorDrop(true)}
                  onChange={(e) => { setFilter((f) => ({ ...f, author: e.target.value })); setAuthorDrop(true); }} />
              </div>
              {authorDrop && filteredAuthors.length > 0 && <div className="author-dropdown">
                <button className="author-opt" onClick={() => { setFilter((f) => ({ ...f, author: "" })); setAuthorDrop(false); }}>
                  <span>全部作者</span><span className="cnt">{q.stats.total}</span>
                </button>
                {filteredAuthors.map((a) => (
                  <button className={`author-opt${filter.author === a.author ? " active" : ""}`} key={a.author}
                    onClick={() => { setFilter((f) => ({ ...f, author: a.author })); setAuthorDrop(false); }}>
                    <span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{a.author}</span>
                    <span className="cnt">{a.count}</span>
                  </button>
                ))}
              </div>}
            </div>
            <div className="scope-tabs">
              {SCOPES.map((s) => (
                <button className={`scope-tab${filter.scope === s ? " active" : ""}`} key={s} onClick={() => setFilter((f) => ({ ...f, scope: s }))}>
                  {s === "最近7天录入" ? "最近7天" : s === "最近标记" ? "最近标记" : s}
                  {scopeCount(s) !== null && <span className="cnt">{scopeCount(s)}</span>}
                </button>
              ))}
            </div>
            <label className="switch-wrap" onClick={(e) => e.stopPropagation()}>
              <span className={`switch${copyMark ? " on" : ""}`} onClick={() => setCopyMark((v) => !v)} />
              <span>复制即标记</span>
            </label>
          </div>

          <div className="table-head">
            <div className="cell cell-chk">
              <button className={`chk${q.rows.length > 0 && selected.size === q.rows.length ? " checked" : selected.size > 0 ? " partial" : ""}`}
                onClick={() => setSelected(selected.size === q.rows.length ? new Set() : new Set(q.rows.map((r) => r.id)))}>
                {selected.size === q.rows.length && q.rows.length > 0 ? <Check size={11} strokeWidth={3} /> : selected.size > 0 ? <span style={{ width: 7, height: 2, background: "var(--accent)", borderRadius: 2 }} /> : null}
              </button>
            </div>
            <div className={`th${filter.sort_col === "author" ? " sorted" : ""}`} onClick={() => toggleSort("author")}>
              作者 <span className="arrow">{arrow("author")}</span>
            </div>
            <div className={`th${filter.sort_col === "code" ? " sorted" : ""}`} onClick={() => toggleSort("code")}>
              代码 <span className="arrow">{arrow("code")}</span>
            </div>
            <div className={`th${filter.sort_col === "created" ? " sorted" : ""}`} onClick={() => toggleSort("created")}>
              录入 <span className="arrow">{arrow("created")}</span>
            </div>
            <div className={`th${filter.sort_col === "done" ? " sorted" : ""}`} onClick={() => toggleSort("done")}>
              下载 <span className="arrow">{arrow("done")}</span>
            </div>
          </div>

          <div className="table-body" ref={tableRef} onClick={() => setCtx(null)}>
            {q.rows.length === 0 ? (
              <div className="empty">
                <div className="empty-title">{filter.scope === "待下载" ? "待下载列表已清空" : "没有符合条件的作品"}</div>
                <div className="empty-sub">在右侧粘贴作者与代码即可登记，或调整上方的筛选条件。</div>
              </div>
            ) : q.rows.map((r, idx) => (
              <div
                id={`row-${r.id}`}
                className={`work-row${r.done ? " done" : ""}${selected.has(r.id) ? " selected" : ""}${anchorId === r.id ? " anchor" : ""}`}
                key={r.id}
                onClick={(e) => rowClick(e, r, idx)}
                onDoubleClick={() => setModal({ type: "edit", row: r })}
                onContextMenu={(e) => {
                  e.preventDefault();
                  if (!selected.has(r.id)) setSelected(new Set([r.id]));
                  setCtx({ x: e.clientX, y: e.clientY, row: r });
                }}
              >
                <div className="cell cell-chk">
                  <button className={`chk${r.done ? " checked" : ""}`} title={r.done ? "恢复为待下载" : "标记为已下载"}
                    onClick={(e) => { e.stopPropagation(); void doToggleDone([r.id], !r.done); }}>
                    {r.done && <Check size={11} strokeWidth={3} />}
                  </button>
                </div>
                <div className="cell author-cell" title={r.author}>{r.author}</div>
                <div className="cell code" title={r.code}>{r.code}</div>
                <div className="cell time" title={r.created_at}>{shortTime(r.created_at)}</div>
                <div className="cell time" title={r.done_at ?? ""}>{shortTime(r.done_at)}</div>
              </div>
            ))}
          </div>

          <div className="action-bar">
            <button className="btn btn-outline" onClick={() => void doCopy(false)} title="复制选中代码 (Ctrl+C)"><Copy size={13} /> 复制选中</button>
            <button className="btn btn-outline" onClick={() => void doCopy(true)} title="复制当前筛选结果的全部代码"><Layers size={13} /> 复制本页</button>
            <button className="btn" disabled={selected.size !== 1} onClick={startEdit}><Pencil size={13} /> 修改</button>
            <button className="btn btn-danger" disabled={selected.size === 0} onClick={() => void doDelete()}><Trash2 size={13} /> 删除</button>
            <button className="btn" disabled={!undoLabel} onClick={() => void doUndo()} title="Ctrl+Shift+Z">
              <Undo2 size={13} /> {undoLabel ?? "撤销"}
            </button>
            <div className="spacer" />
            <div className="popover-anchor" onClick={(e) => e.stopPropagation()}>
              <button className="btn" onClick={() => setMenu(menu === "more" ? null : "more")}>更多 <ChevronDown size={12} /></button>
              {menu === "more" && <div className="popover">
                <button className="menu-item" disabled={selected.size === 0} onClick={() => { setMenu(null); startReplaceAuthors(); }}><Users size={14} className="mi-icon" /><span className="mi-label">改作者… (F2)</span></button>
                <button className="menu-item" disabled={selected.size !== 1} onClick={() => { setMenu(null); startCollaborators(); }}><UserRound size={14} className="mi-icon" /><span className="mi-label">合作者… (F3)</span></button>
                <button className="menu-item" disabled={selected.size === 0} onClick={() => { setMenu(null); const r = q.rows.find((x) => selected.has(x.id)); if (r) { setAuthorBox(r.author); void api.setConfigAuthor(r.author); } }}>
                  <UserRound size={14} className="mi-icon" /><span className="mi-label">把作者填到录入框</span>
                </button>
                <div className="menu-sep" />
                <button className="menu-item" onClick={() => { setMenu(null); void api.setPageDone(filter, true).then(() => refresh()); }}><Check size={14} className="mi-icon" /><span className="mi-label">本页全部标为已下载</span></button>
                <button className="menu-item" onClick={() => { setMenu(null); void api.setPageDone(filter, false).then(() => refresh()); }}><Check size={14} className="mi-icon" /><span className="mi-label">本页全部恢复待下载</span></button>
                <div className="menu-sep" />
                <button className="menu-item" onClick={() => { setMenu(null); void api.getLastCopy().then((d) => d ? setModal({ type: "lastCopy", data: d }) : notify("还没有复制记录", "warn")); }}>
                  <ClipboardList size={14} className="mi-icon" /><span className="mi-label">核对上次复制…</span>
                </button>
                <button className="menu-item" onClick={() => { setMenu(null); setModal({ type: "shortcuts" }); }}>
                  <Keyboard size={14} className="mi-icon" /><span className="mi-label">快捷键速查…</span>
                </button>
              </div>}
            </div>
          </div>

          <div className="copy-bar">
            <span style={{ fontSize: 11.5, color: "var(--text-muted)" }}>分隔符</span>
            <div className="seg-mini">
              {SEPARATORS.map((s) => <button className={separator === s ? "active" : ""} key={s} onClick={() => setSeparator(s)}>{s}</button>)}
            </div>
            <label className="switch-wrap" onClick={(e) => e.stopPropagation()}>
              <span className={`switch${withAuthor ? " on" : ""}`} onClick={() => setWithAuthor((v) => !v)} />
              <span>带作者名</span>
            </label>
            <div className="spacer" />
            <span style={{ fontSize: 11, color: "var(--text-muted)" }}>Shift+Ctrl+C 仅复制不标记</span>
          </div>

          <div className="summary-bar">
            <span>本页 <strong>{q.filter_subtotal}</strong> 条 · 已选 <strong>{selected.size}</strong> 条</span>
            <span>{filter.author && filter.author !== "全部作者" ? `「${filter.author}」共 ${q.author_subtotal} 条` : `共 ${q.stats.total} 条作品 · ${q.stats.authors} 位作者`}</span>
          </div>
        </main>

        {/* Right: entry */}
        <aside className="entry-pane">
          <div className="pane-title"><h2>录入作品</h2><span className="hint">粘贴即识别</span></div>
          <div className="entry-author-row">
            <input ref={entryAuthorRef} className="input" placeholder="作者（留空自动处理，可多位）" value={authorBox}
              onChange={(e) => setAuthorBox(e.target.value)} />
            <button className="btn btn-outline" onClick={() => void doAnon()} title="分配下一个匿名号 (Ctrl+Shift+N)">
              <Sparkles size={13} /> 分配匿名号
            </button>
          </div>
          <div className={`recog-banner mode-${preview?.mode ?? "pure"}`}>
            <Layers size={13} style={{ flex: "none" }} />
            <span>{preview?.mode_label ?? "智能识别：纯代码 · 作者来自作者框"}</span>
          </div>
          <textarea ref={codeRef} className="code-box" value={codeText} placeholder={"粘贴作品代码，支持多种格式：\n\n纯代码：换行 / 空格 / 逗号分隔\n首行作者：第一行写作者，后面全是代码（重复的作者行自动忽略）\n作者行+代码行：作者单独成行，作用于其后的代码\n每行作者+代码：作者<TAB>代码\n\nCtrl+Enter 查重并写入"}
            onChange={(e) => setCodeText(e.target.value)} />
          <div className="preview-card">
            <div className="preview-head">
              <span>查重预览</span>
              <div className="preview-stats">
                <span className="pill ok">可写 {previewStats.writable}</span>
                <span className="pill neutral">已存在 {previewStats.existing}</span>
                {previewStats.similar > 0 && <span className="pill warn">可能打错 {previewStats.similar}</span>}
              </div>
            </div>
            {!preview || preview.items.length === 0 ? (
              <div style={{ padding: "14px 12px", fontSize: 11.5, color: "var(--text-muted)" }}>
                粘贴代码后自动查重，忽略大小写；下划线转为连字符。
              </div>
            ) : <PreviewRows items={preview.items} similar={preview.similar} />}
            {(preview?.underscore_fixed ?? 0) > 0 && (
              <div className="preview-note">已将 {preview!.underscore_fixed} 条代码中的下划线转为连字符</div>
            )}
          </div>
          <div className="entry-footer">
            <button className="btn btn-primary full" disabled={!codeText.trim() || (preview?.writable ?? 0) === 0}
              onClick={() => void doWrite()}>
              查重并写入 <span className="kbd">Ctrl+Enter</span>
            </button>
          </div>
        </aside>
      </div>

      {/* ---------------- Status bar ---------------- */}
      <footer className="statusbar">
        <button className="status-msg" onClick={() => { void api.getHistory().then((items) => setModal({ type: "history", items })); }}
          title="点击查看最近 30 条操作">
          <span className={`dot ${status.kind}`} />
          <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>{status.text}</span>
          {status.kind === "muted" && <History size={12} />}
        </button>
        <div className="status-stats">
          <span>总计 <b>{q.stats.total}</b></span>
          <span>待下载 <b>{q.stats.pending}</b></span>
          <span>已下载 <b>{q.stats.done}</b></span>
          <span>作者 <b>{q.stats.authors}</b></span>
        </div>
      </footer>

      {/* ---------------- Toasts ---------------- */}
      <div className="toast-stack">
        {toasts.map((t) => (
          <div className={`toast ${t.kind}`} key={t.id}>
            <span className="ti">{t.kind === "bad" ? <ShieldCheck size={15} /> : t.kind === "warn" ? <History size={15} /> : <Check size={15} />}</span>
            <span className="body">{t.text}</span>
            {t.action && <button className="btn btn-sm btn-outline" onClick={() => { t.action!.fn(); setToasts((p) => p.filter((x) => x.id !== t.id)); }}>{t.action.label}</button>}
            <button className="btn btn-icon btn-sm close" onClick={() => setToasts((p) => p.filter((x) => x.id !== t.id))}><X size={12} /></button>
          </div>
        ))}
      </div>

      {/* ---------------- Context menu ---------------- */}
      {ctx && <div className="ctx-menu" style={{ left: Math.min(ctx.x, window.innerWidth - 220), top: Math.min(ctx.y, window.innerHeight - 400) }}
        onClick={(e) => e.stopPropagation()}>
        {contextItems.map((it, i) => it.sep
          ? <div className="menu-sep" key={i} />
          : <button className="menu-item" key={i} style={it.danger ? { color: "var(--danger)" } : undefined}
              onClick={() => { setCtx(null); it.fn?.(); }}>
              <span className="mi-icon">{it.icon}</span><span className="mi-label">{it.label}</span>
            </button>)}
      </div>}

      {/* ---------------- Modals ---------------- */}
      {modal?.type === "confirm" && <ConfirmDialog title={modal.title} message={modal.message}
        confirmText={modal.confirmText} danger={modal.danger} onConfirm={modal.onConfirm} onClose={closeModal} />}
      {modal?.type === "similar" && <ConfirmDialog title="可能打错代码" danger confirmText="仍要写入"
        message={<>
          新代码与库中已有代码只差 1 位（长度 ≥ 6 且非连续数字编号），请再确认一次：
          <div style={{ marginTop: 10, display: "flex", flexDirection: "column", gap: 4 }}>
            {modal.similar.slice(0, 8).map((s, i) => (
              <div key={i} className="pill warn" style={{ alignSelf: "flex-start" }}>
                {s.new_code} ≈ {s.existing_code}（{s.author}{s.done ? "·已下载" : ""}）
              </div>
            ))}
            {modal.similar.length > 8 && <div style={{ color: "var(--text-muted)", fontSize: 11 }}>另有 {modal.similar.length - 8} 条…</div>}
          </div>
        </>}
        onConfirm={() => { const retry = modal.retry; setModal(null); retry(); }}
        onClose={closeModal} />}
      {modal?.type === "edit" && <EditWorkDialog row={modal.row} onClose={closeModal}
        onSave={async (code, author) => { await api.updateWork(modal.row.id, code, author); notify("已修改作品", "ok"); await refresh(); }} />}
      {modal?.type === "replaceAuthors" && <ReplaceAuthorsDialog count={modal.ids.length} initial={modal.initial} onClose={closeModal}
        onSave={async (author) => { const n = await api.replaceAuthors(modal.ids, author); notify(`已修改 ${n} 条作品的作者`, "ok"); await refresh(); }} />}
      {modal?.type === "collaborators" && <CollaboratorsDialog row={modal.row} onClose={closeModal}
        onSave={async (authors) => { await api.setWorkAuthors(modal.row.id, authors); notify("已更新合作者", "ok"); await refresh(); }} />}
      {modal?.type === "authorManager" && <AuthorManagerDialog authors={q.authors} onClose={closeModal}
        onRename={async (old, next) => { const n = await api.renameAuthor(old, next); notify(`已改名 ${n} 条`, "ok"); await refresh(); }}
        onMerge={async (olds, target) => { const n = await api.mergeAuthors(olds, target); notify(`已合并 ${n} 条 → ${target}`, "ok"); await refresh(); }} />}
      {modal?.type === "backfill" && <BackfillDialog onClose={closeModal}
        onBackfill={async (ids, author) => {
          const n = await api.backfillUnknown(ids, author);
          notify(`已回填 ${n} 条 → ${author}`, "ok", { label: "撤销", fn: () => void doUndo() });
          await refresh();
        }} />}
      {modal?.type === "import" && <ImportDialog path={modal.path} fallbackAuthor={authorBox} onClose={closeModal}
        onCommit={async (items, allowSimilar) => {
          const res = await api.commitImport(items, allowSimilar);
          if (res.needs_similar_confirm) {
            setModal({ type: "similar", similar: res.similar,
              retry: () => { void api.commitImport(items, true).then(async (r2) => {
                notify(r2.status_text, "ok", { label: "撤销", fn: () => void doUndo() });
                await refresh(r2.ids);
              }).catch(err); } });
            return;
          }
          notify(res.status_text, "ok", { label: "撤销", fn: () => void doUndo() });
          await refresh(res.ids);
        }} />}
      {modal?.type === "backup" && <BackupDialog onClose={closeModal} onChanged={async () => { await refresh(); }} />}
      {modal?.type === "lastCopy" && <LastCopyDialog data={modal.data} onClose={closeModal} />}
      {modal?.type === "history" && <HistoryDialog items={modal.items} onClose={closeModal} />}
      {modal?.type === "shortcuts" && <ShortcutsDialog onClose={closeModal} />}
    </div>
  );
}
