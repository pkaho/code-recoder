import React, { useEffect, useMemo, useState } from "react";
import { X, Search, Plus, Check, RefreshCw } from "lucide-react";
import { api } from "../api";
import type {
  AuthorCount, BackupInfo, HistoryEntry, ImportPreview, LastCopy,
  ParsedItem, SimilarHit, WorkRow,
} from "../types";

export function Modal({ title, subtitle, wide, onClose, children, footer }: {
  title: string; subtitle?: string; wide?: boolean; onClose: () => void;
  children: React.ReactNode; footer?: React.ReactNode;
}) {
  useEffect(() => {
    const h = (e: KeyboardEvent) => { if (e.key === "Escape") { e.stopPropagation(); onClose(); } };
    window.addEventListener("keydown", h, true);
    return () => window.removeEventListener("keydown", h, true);
  }, [onClose]);
  return (
    <div className="modal-mask" onMouseDown={(e) => { if (e.target === e.currentTarget) onClose(); }}>
      <div className={`modal${wide ? " wide" : ""}`} onKeyDown={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <div>
            <h3>{title}</h3>
            {subtitle && <div className="sub">{subtitle}</div>}
          </div>
          <button className="btn btn-icon" onClick={onClose} aria-label="关闭"><X size={16} /></button>
        </div>
        <div className="modal-body">{children}</div>
        {footer && <div className="modal-foot">{footer}</div>}
      </div>
    </div>
  );
}

export function ConfirmDialog({ title, message, confirmText = "确定", danger, onConfirm, onClose }: {
  title: string; message: React.ReactNode; confirmText?: string; danger?: boolean;
  onConfirm: () => void; onClose: () => void;
}) {
  return (
    <Modal title={title} onClose={onClose} footer={<>
      <button className="btn btn-outline" onClick={onClose}>取消</button>
      <button className="btn btn-outline" style={danger ? { background: "var(--danger)", color: "#fff", borderColor: "var(--danger)" } : undefined}
        onClick={onConfirm} autoFocus>{confirmText}</button>
    </>}>
      <div style={{ fontSize: 13, lineHeight: 1.65 }}>{message}</div>
    </Modal>
  );
}

export function EditWorkDialog({ row, onSave, onClose }: {
  row: WorkRow; onSave: (code: string, author: string) => Promise<void>; onClose: () => void;
}) {
  const [code, setCode] = useState(row.code);
  const [author, setAuthor] = useState(row.author);
  const [err, setErr] = useState("");
  const [saving, setSaving] = useState(false);
  const submit = async () => {
    setSaving(true); setErr("");
    try { await onSave(code, author); onClose(); }
    catch (e) { setErr(String(e)); }
    finally { setSaving(false); }
  };
  return (
    <Modal title="修改作品" subtitle={`录入于 ${row.created_at}`} onClose={onClose} footer={<>
      <button className="btn btn-outline" onClick={onClose}>取消</button>
      <button className="btn btn-outline" disabled={saving} onClick={submit}>保存修改</button>
    </>}>
      <div>
        <label className="form-label">作品代码</label>
        <input className="input" value={code} onChange={(e) => setCode(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter") void submit(); }} autoFocus />
      </div>
      <div>
        <label className="form-label">作者（多位用顿号分隔）</label>
        <input className="input" value={author} onChange={(e) => setAuthor(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter") void submit(); }} />
        <div className="form-help">仅修改代码与作者，下载状态和时间保持不变。</div>
      </div>
      {err && <div className="pill danger" style={{ alignSelf: "flex-start" }}>{err}</div>}
    </Modal>
  );
}

export function ReplaceAuthorsDialog({ count, initial, onSave, onClose }: {
  count: number; initial: string; onSave: (author: string) => Promise<void>; onClose: () => void;
}) {
  const [author, setAuthor] = useState(initial);
  const [err, setErr] = useState("");
  const submit = async () => {
    try { await onSave(author); onClose(); } catch (e) { setErr(String(e)); }
  };
  return (
    <Modal title="整体改作者" subtitle={`将替换所选 ${count} 条作品的全部作者`} onClose={onClose} footer={<>
      <button className="btn btn-outline" onClick={onClose}>取消</button>
      <button className="btn btn-outline" onClick={submit}>应用</button>
    </>}>
      <div>
        <label className="form-label">新作者（可多位，用顿号 / 逗号 / 斜杠 / 加号分隔）</label>
        <input className="input" value={author} onChange={(e) => setAuthor(e.target.value)}
          onKeyDown={(e) => { if (e.key === "Enter") void submit(); }} autoFocus />
        <div className="form-help">合作作品中原有的其他作者也会被整体替换。</div>
      </div>
      {err && <div className="pill danger" style={{ alignSelf: "flex-start" }}>{err}</div>}
    </Modal>
  );
}

export function CollaboratorsDialog({ row, onSave, onClose }: {
  row: WorkRow; onSave: (authors: string[]) => Promise<void>; onClose: () => void;
}) {
  const [current, setCurrent] = useState<string[]>([]);
  const [addText, setAddText] = useState("");
  const [err, setErr] = useState("");
  useEffect(() => { void api.getWorkAuthors(row.id).then(setCurrent); }, [row.id]);
  const add = () => {
    const parts = addText.split(/[、,，/|+]+/).map((s) => s.trim()).filter(Boolean);
    setCurrent((prev) => [...prev, ...parts.filter((p) => !prev.includes(p))]);
    setAddText("");
  };
  const submit = async () => {
    try { await onSave(current); onClose(); } catch (e) { setErr(String(e)); }
  };
  return (
    <Modal title="合作者管理" subtitle={row.code} onClose={onClose} footer={<>
      <button className="btn btn-outline" onClick={onClose}>取消</button>
      <button className="btn btn-outline" onClick={submit}>保存</button>
    </>}>
      <div>
        <label className="form-label">勾选保留，取消勾选即移除（至少保留一位）</label>
        <div className="check-list">
          {current.length === 0 && <div style={{ padding: 12, color: "var(--text-muted)" }}>加载中…</div>}
          {current.map((a) => (
            <label className="check-row" key={a}>
              <input type="checkbox" checked onChange={() => {
                if (current.length <= 1) { setErr("至少保留一位作者"); return; }
                setErr(""); setCurrent((prev) => prev.filter((x) => x !== a));
              }} />
              <span>{a}</span>
            </label>
          ))}
        </div>
      </div>
      <div style={{ display: "flex", gap: 6 }}>
        <input className="input" placeholder="输入要追加的作者，多位用顿号" value={addText}
          onChange={(e) => setAddText(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") add(); }} />
        <button className="btn btn-outline" onClick={add}><Plus size={14} /> 追加</button>
      </div>
      {err && <div className="pill danger" style={{ alignSelf: "flex-start" }}>{err}</div>}
    </Modal>
  );
}

export function AuthorManagerDialog({ authors, onRename, onMerge, onClose }: {
  authors: AuthorCount[];
  onRename: (old: string, next: string) => Promise<void>;
  onMerge: (olds: string[], target: string) => Promise<void>;
  onClose: () => void;
}) {
  const [tab, setTab] = useState<"rename" | "merge">("rename");
  const [keyword, setKeyword] = useState("");
  const [selected, setSelected] = useState<string[]>([]);
  const [newName, setNewName] = useState("");
  const [err, setErr] = useState("");
  const filtered = useMemo(() => authors.filter((a) => a.author.toLowerCase().includes(keyword.trim().toLowerCase())), [authors, keyword]);
  const act = async () => {
    setErr("");
    try {
      if (tab === "rename") {
        if (selected.length !== 1) throw new Error("请选一位作者");
        await onRename(selected[0], newName);
      } else {
        if (selected.length < 2) throw new Error("请至少选两位作者");
        await onMerge(selected, newName);
      }
      onClose();
    } catch (e) { setErr(String(e)); }
  };
  const toggle = (name: string) => {
    setErr("");
    if (tab === "rename") setSelected([name]);
    else setSelected((prev) => prev.includes(name) ? prev.filter((x) => x !== name) : [...prev, name]);
  };
  return (
    <Modal title="作者管理" subtitle="改名与合并均基于作者索引，合作作品不会误伤其他作者" wide onClose={onClose} footer={<>
      <span style={{ flex: 1, color: "var(--text-muted)", fontSize: 11.5 }}>
        已选 {selected.length} 位 · 共 {authors.length} 位作者
      </span>
      <button className="btn btn-outline" onClick={onClose}>关闭</button>
      <button className="btn btn-outline" onClick={act}>{tab === "rename" ? "改名" : "合并"}</button>
    </>}>
      <div className="tabs">
        <button className={tab === "rename" ? "active" : ""} onClick={() => { setTab("rename"); setSelected([]); setErr(""); }}>选一位改名</button>
        <button className={tab === "merge" ? "active" : ""} onClick={() => { setTab("merge"); setSelected([]); setErr(""); }}>选多位合并</button>
      </div>
      <div className="field">
        <span className="f-icon"><Search size={14} /></span>
        <input className="input" placeholder="查找作者…" value={keyword} onChange={(e) => setKeyword(e.target.value)} />
      </div>
      <div className="check-list" style={{ maxHeight: 210 }}>
        {filtered.map((a) => (
          <label className="check-row" key={a.author} onClick={(e) => { e.preventDefault(); toggle(a.author); }}>
            {tab === "rename"
              ? <input type="radio" name="author-pick" checked={selected.includes(a.author)} onChange={() => toggle(a.author)} />
              : <input type="checkbox" checked={selected.includes(a.author)} onChange={() => toggle(a.author)} />}
            <span style={{ flex: 1, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{a.author}</span>
            <span className="meta">{a.count} 条</span>
          </label>
        ))}
      </div>
      <div>
        <label className="form-label">{tab === "rename" ? "新作者名" : "合并到的目标作者名"}</label>
        <input className="input" value={newName} onChange={(e) => setNewName(e.target.value)}
          placeholder={tab === "rename" ? "输入新名字" : "输入合并后的名字"} />
      </div>
      {err && <div className="pill danger" style={{ alignSelf: "flex-start" }}>{err}</div>}
    </Modal>
  );
}

export function BackfillDialog({ onBackfill, onClose }: {
  onBackfill: (ids: number[], author: string) => Promise<void>;
  onClose: () => void;
}) {
  const [keyword, setKeyword] = useState("");
  const [datePrefix, setDatePrefix] = useState("");
  const [rows, setRows] = useState<WorkRow[]>([]);
  const [checked, setChecked] = useState<Set<number>>(new Set());
  const [author, setAuthor] = useState("");
  const [err, setErr] = useState("");
  const [lastIdx, setLastIdx] = useState<number | null>(null);

  useEffect(() => {
    const t = setTimeout(() => { void api.unknownWorks(keyword, datePrefix).then(setRows); }, 120);
    return () => clearTimeout(t);
  }, [keyword, datePrefix]);
  useEffect(() => { setChecked(new Set()); setLastIdx(null); }, [rows]);

  const toggle = (id: number, idx: number, e: React.MouseEvent) => {
    setChecked((prev) => {
      const next = new Set(prev);
      if (e.shiftKey && lastIdx !== null) {
        const [a, b] = [Math.min(lastIdx, idx), Math.max(lastIdx, idx)];
        const on = !next.has(id);
        for (let i = a; i <= b; i++) { if (on) next.add(rows[i].id); else next.delete(rows[i].id); }
      } else if (e.ctrlKey || e.metaKey) {
        if (next.has(id)) next.delete(id); else next.add(id);
      } else {
        if (next.size === 1 && next.has(id)) next.clear();
        else { next.clear(); next.add(id); }
      }
      return next;
    });
    setLastIdx(idx);
  };
  const submit = async () => {
    setErr("");
    try {
      if (checked.size === 0) throw new Error("请先勾选要回填的作品");
      if (!author.trim()) throw new Error("请填写目标作者");
      await onBackfill([...checked], author);
      onClose();
    } catch (e) { setErr(String(e)); }
  };
  return (
    <Modal title="回填未标注作者" subtitle={`当前共 ${rows.length} 条未标注作品`} wide onClose={onClose} footer={<>
      <span style={{ flex: 1, color: "var(--text-muted)", fontSize: 11.5 }}>已选 {checked.size} 条 · 可 Ctrl / Shift 多选</span>
      <button className="btn btn-outline" onClick={onClose}>取消</button>
      <button className="btn btn-outline" onClick={submit}>回填选中</button>
    </>}>
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 9 }}>
        <input className="input" placeholder="按代码关键字筛选…" value={keyword} onChange={(e) => setKeyword(e.target.value)} />
        <input className="input" placeholder="按录入日期前缀筛选，如 2026-12-19" value={datePrefix} onChange={(e) => setDatePrefix(e.target.value)} />
      </div>
      <div style={{ display: "flex", gap: 6 }}>
        <button className="btn btn-sm btn-outline" onClick={() => setChecked(new Set(rows.map((r) => r.id)))}>全选</button>
        <button className="btn btn-sm btn-outline" onClick={() => setChecked(new Set())}>全不选</button>
      </div>
      <div className="check-list" style={{ maxHeight: 230 }}>
        {rows.length === 0 && <div style={{ padding: 16, textAlign: "center", color: "var(--text-muted)" }}>没有符合条件的未标注作品</div>}
        {rows.map((r, i) => (
          <div className="check-row" key={r.id} onClick={(e) => toggle(r.id, i, e)}>
            <div className={`chk${checked.has(r.id) ? " checked" : ""}`}><Check size={11} strokeWidth={3} /></div>
            <span className="code" style={{ flex: 1 }}>{r.code}</span>
            <span className="meta">{r.created_at.slice(0, 16)}</span>
          </div>
        ))}
      </div>
      <div>
        <label className="form-label">目标作者（多位用顿号）</label>
        <input className="input" value={author} onChange={(e) => setAuthor(e.target.value)} placeholder="输入作者名…" />
        <div className="form-help">回填后可用 Ctrl+Z 整批撤销。</div>
      </div>
      {err && <div className="pill danger" style={{ alignSelf: "flex-start" }}>{err}</div>}
    </Modal>
  );
}

export function PreviewRows({ items, similar }: { items: ParsedItem[]; similar?: SimilarHit[] }) {
  return <>
    <div className="preview-list">
      {items.slice(0, 60).map((it, i) => (
        <div className={`preview-row ${it.status}`} key={`${it.code}-${i}`}>
          <span className="p-code" title={it.code}>{it.code}</span>
          {it.status === "new" && <span className="pill ok">可写</span>}
          {it.status === "exists" && <>
            <span className="pill neutral">已存在</span>
            <span className="p-author" title={it.exists_author ?? ""}>{it.exists_author}</span>
          </>}
          {it.status === "similar" && <>
            <span className="pill warn">可能打错</span>
            <span className="p-author" title={it.similar_to ?? ""}>≈ {it.similar_to}</span>
          </>}
          {it.status === "new" && <span className="p-author">{it.author}</span>}
        </div>
      ))}
      {items.length > 60 && <div style={{ padding: "6px 10px", color: "var(--text-muted)", fontSize: 11 }}>其余 {items.length - 60} 条已省略…</div>}
    </div>
    {similar && similar.length > 0 && (
      <div className="preview-note" style={{ color: "var(--warn)" }}>
        与库中已有代码只差 1 位，写入前会再确认一次（连续数字编号不会误报）
      </div>
    )}
  </>;
}

export function ImportDialog({ path, fallbackAuthor, onCommit, onClose }: {
  path: string; fallbackAuthor: string;
  onCommit: (items: [string, string][], allowSimilar: boolean) => Promise<void>;
  onClose: () => void;
}) {
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [err, setErr] = useState("");
  const [loading, setLoading] = useState(true);
  useEffect(() => {
    void api.previewImport(path, fallbackAuthor).then((p) => { setPreview(p); setLoading(false); });
  }, [path, fallbackAuthor]);
  const commit = async (allowSimilar: boolean) => {
    if (!preview) return;
    try {
      await onCommit(preview.items.map((i) => [i.author, i.code]), allowSimilar);
      onClose();
    } catch (e) { setErr(String(e)); }
  };
  return (
    <Modal title="导入清单预览" subtitle={`${path.split(/[\\/]/).pop()} · ${preview?.encoding ?? "识别中"}`} wide onClose={onClose} footer={<>
      <button className="btn btn-outline" onClick={onClose}>取消</button>
      <button className="btn btn-outline" disabled={!preview || preview.writable === 0} onClick={() => void commit(false)}>
        导入 {preview?.writable ?? 0} 条
      </button>
    </>}>
      {loading && <div style={{ color: "var(--text-muted)" }}>正在解析…</div>}
      {preview && <>
        <div className="preview-stats">
          <span className="pill ok">可导入 {preview.writable}</span>
          <span className="pill neutral">已存在 {preview.existing}</span>
          <span className="pill warn">相似 {preview.similar.length}</span>
          <span className="pill neutral">共 {preview.total_lines} 行</span>
          {preview.underscore_fixed > 0 && <span className="pill neutral">规范化 {preview.underscore_fixed} 条下划线</span>}
        </div>
        <div className="preview-card" style={{ maxHeight: 260 }}><PreviewRows items={preview.items} similar={preview.similar} /></div>
        {preview.similar.length > 0 && (
          <div style={{ display: "flex", justifyContent: "flex-end" }}>
            <button className="btn btn-sm btn-outline" onClick={() => void commit(true)}>仍要导入（含相似代码）</button>
          </div>
        )}
      </>}
      {err && <div className="pill danger" style={{ alignSelf: "flex-start" }}>{err}</div>}
    </Modal>
  );
}

export function BackupDialog({ onChanged, onClose }: { onChanged: () => Promise<void>; onClose: () => void }) {
  const [items, setItems] = useState<BackupInfo[]>([]);
  const [name, setName] = useState("");
  const [err, setErr] = useState("");
  const refresh = () => { void api.listBackups().then(setItems); };
  useEffect(refresh, []);
  const create = async () => {
    try { await api.createBackup(name.trim() || null); setName(""); refresh(); await onChanged(); }
    catch (e) { setErr(String(e)); }
  };
  const restore = async (path: string) => {
    try {
      await api.restoreBackup(path);
      await onChanged();
      onClose();
    } catch (e) { setErr(String(e)); }
  };
  return (
    <Modal title="备份与恢复" subtitle="备份为整库文件复制，含作品与作者索引两张表" wide onClose={onClose} footer={<>
      <button className="btn btn-outline" onClick={onClose}>关闭</button>
    </>}>
      <div style={{ display: "flex", gap: 7 }}>
        <input className="input" placeholder="备份名（留空自动命名，绝不重名）" value={name} onChange={(e) => setName(e.target.value)} />
        <button className="btn btn-outline" onClick={() => void create()}><Plus size={14} /> 立即备份</button>
      </div>
      <div style={{ display: "flex", flexDirection: "column", gap: 7, maxHeight: 320, overflowY: "auto" }}>
        {items.length === 0 && <div style={{ padding: 18, textAlign: "center", color: "var(--text-muted)" }}>当前库旁还没有备份文件</div>}
        {items.map((b) => (
          <div className="backup-row" key={b.path}>
            <div className="info">
              <div className="name" title={b.name}>{b.name}</div>
              <div className="meta">{b.modified} · {(b.size / 1024).toFixed(0)} KB{b.records !== null ? ` · ${b.records} 条记录` : ""}</div>
            </div>
            <button className="btn btn-sm btn-outline" onClick={() => void restore(b.path)}><RefreshCw size={13} /> 恢复</button>
          </div>
        ))}
      </div>
      {err && <div className="pill danger" style={{ alignSelf: "flex-start" }}>{err}</div>}
    </Modal>
  );
}

export function LastCopyDialog({ data, onClose }: { data: LastCopy; onClose: () => void }) {
  return (
    <Modal title="核对上次复制" subtitle={`${data.time} · 共 ${data.count} 条 · ${data.marked ? "已标记下载" : "仅复制未标记"}`} wide onClose={onClose} footer={<>
      <button className="btn btn-outline" onClick={onClose}>关闭</button>
    </>}>
      <div className="mono-list">{data.text}</div>
    </Modal>
  );
}

export function HistoryDialog({ items, onClose }: { items: HistoryEntry[]; onClose: () => void }) {
  return (
    <Modal title="最近操作" subtitle="最近 30 条操作记录" onClose={onClose} footer={<>
      <button className="btn btn-outline" onClick={onClose}>关闭</button>
    </>}>
      <div className="history-list">
        {items.length === 0 && <div style={{ padding: 16, color: "var(--text-muted)" }}>暂无记录</div>}
        {items.map((h, i) => (
          <div className="history-row" key={i}>
            <span className="t">{h.time}</span>
            <span className="l">{h.label}</span>
            <span className="d" title={h.detail}>{h.detail}</span>
          </div>
        ))}
      </div>
    </Modal>
  );
}

const SHORTCUTS: [string, string][] = [
  ["Ctrl+Enter", "在代码框中查重并写入"],
  ["Ctrl+Z", "代码框内撤文字 / 表格聚焦时撤销数据操作"],
  ["Ctrl+Shift+Z", "任意焦点撤销上一步数据操作"],
  ["Ctrl+K", "聚焦筛选框"],
  ["Ctrl+N", "聚焦录入作者框并全选"],
  ["Ctrl+Shift+N", "分配下一个匿名号"],
  ["筛选框回车", "全选当前筛选结果"],
  ["筛选框 Esc", "清空筛选条件"],
  ["空格", "切换选中项的已下载标记"],
  ["Ctrl+C", "复制选中代码（默认同时标记）"],
  ["Shift+Ctrl+C", "仅复制，不标记"],
  ["Ctrl+A", "全选当前列表"],
  ["双击 / F4", "修改代码 / 作者"],
  ["F2", "整体改作者（可多选）"],
  ["F3", "合作者（单条作品）"],
  ["Del", "删除选中（可撤销）"],
];

export function ShortcutsDialog({ onClose }: { onClose: () => void }) {
  return (
    <Modal title="快捷键速查" onClose={onClose} footer={<button className="btn btn-outline" onClick={onClose}>知道了</button>}>
      <div className="shortcut-grid">
        {SHORTCUTS.map(([k, v]) => (
          <div className="shortcut-row" key={k}>
            <span style={{ color: "var(--text-muted)" }}>{v}</span>
            <span className="kbd">{k}</span>
          </div>
        ))}
      </div>
    </Modal>
  );
}
