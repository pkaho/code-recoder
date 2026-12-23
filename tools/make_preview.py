# -*- coding: utf-8 -*-
"""Generate a static UI preview (dist/preview.html) with mocked Tauri IPC."""
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DIST = os.path.join(ROOT, "dist")
src = open(os.path.join(DIST, "index.html"), encoding="utf-8").read()

MOCK = r"""
<script>
(() => {
  const mk = (id, author, code, done, day, hh) => ({
    id, author, code, done,
    created_at: `2026-12-${day} ${hh}:12:34`,
    done_at: done ? `2026-12-${day} ${hh}:40:02` : null,
  });
  const rows = [
    mk(1, '夏乃向日葵、乙叶酱', 'STARS-016', false, '23', '20'),
    mk(2, '夏乃向日葵', '4805309', false, '23', '19'),
    mk(3, '匿名20', '042517-419', false, '23', '19'),
    mk(4, 'AIKA', 'HEYZO-3548', false, '23', '18'),
    mk(5, 'Akari Naejo', 'MIDE-908', false, '23', '17'),
    mk(6, '未标注', '4805310', false, '22', '22'),
    mk(7, '乙叶酱', '042517-420', true, '22', '21'),
    mk(8, 'Chito-chan', 'ABP-918', false, '22', '20'),
    mk(9, '夏乃向日葵', '4805308', true, '22', '16'),
    mk(10, 'Achan', 'MIDE-907', false, '21', '15'),
    mk(11, '匿名19', 'STARS-015', false, '21', '14'),
    mk(12, 'Adelina', 'IPX-482', true, '20', '19'),
    mk(13, 'Amane', 'SSNI-882', false, '20', '12'),
    mk(14, 'Asahi', '4805311', false, '19', '11'),
    mk(15, 'Ayana', '042517-421', true, '19', '10'),
  ];
  const filterRows = (f) => rows.filter(r => {
    if (f.scope === '待下载' && r.done) return false;
    if (f.scope === '已下载' && !r.done) return false;
    if (f.keyword && !(r.author + r.code).toLowerCase().includes(f.keyword.toLowerCase())) return false;
    if (f.author && f.author !== '全部作者' && !r.author.includes(f.author)) return false;
    return true;
  }).sort((a,b) => (f.sort_col === 'code' ? a.code.localeCompare(b.code) : b.created_at.localeCompare(a.created_at))
    * (f.sort_dir === 'asc' ? -1 : 1) * (f.sort_col === 'created' ? -1 : 1));

  const authors = [...new Set(rows.flatMap(r => r.author.split('、')))].sort()
    .map(a => ({ author: a, count: rows.filter(r => r.author.includes(a)).length }));
  const stats = { total: 1379, pending: 520, done: 859, authors: 246 };

  const isDark = location.search.includes('dark');
  const respond = async (cmd, args = {}) => {
    switch (cmd) {
      case 'bootstrap': return {
        db_path: 'C:\\Users\\panjh\\Desktop\\movie_code_recoder\\works.db',
        app_dir: 'C:\\Users\\panjh\\Desktop\\movie_code_recoder',
        author: '夏乃向日葵', theme: isDark ? 'nord-dark' : 'nord-light', recent_dbs: [],
        stats, history: [
          { time:'20:44:12', label:'写入', detail:'『夏乃向日葵』写入 3 条：4805309、STARS-016…' },
          { time:'20:40:03', label:'复制代码', detail:'12 条，已标记' },
        ]
      };
      case 'query_works': {
        const rs = filterRows(args.filter);
        return { rows: rs, stats, authors, filter_subtotal: rs.length,
          author_subtotal: args.filter?.author ? (authors.find(a=>a.author===args.filter.author)?.count ?? rs.length) : rs.length };
      }
      case 'preview_input': {
        const text = (args.text || '').trim();
        const codes = text ? text.split(/[\s,，、;；|]+/).filter(Boolean) : [];
        const items = codes.slice(0, 20).map((c, i) => ({
          author: args.author || '夏乃向日葵', code: c.replace('_','-'),
          status: c === '4805309' ? 'exists' : 'new',
          exists_author: c === '4805309' ? '夏乃向日葵·已下载' : null,
          exists_done: c === '4805309', similar_to: null,
        }));
        return { mode:'pure', mode_label:'智能识别：纯代码 · 作者来自作者框',
          items, writable: items.filter(i=>i.status!=='exists').length,
          existing: items.filter(i=>i.status==='exists').length,
          similar: [], underscore_fixed: 0, default_anonymous: null, ignored_tokens: 0 };
      }
      case 'undo_label': return '撤销写入';
      case 'next_anonymous': return '匿名21';
      case 'get_history': return [
        { time:'20:44:12', label:'写入', detail:'『夏乃向日葵』写入 3 条：4805309、STARS-016…' },
        { time:'20:40:03', label:'复制代码', detail:'12 条，已标记' },
        { time:'19:26:38', label:'删除', detail:'1 条（已自动备份，可撤销）' },
      ];
      case 'set_theme': case 'set_config_author': case 'apply_theme_caption':
      case 'log_frontend_error': return null;
      default: return null;
    }
  };
  window.__TAURI_INTERNALS__ = { invoke: respond, transformCallback: (cb) => cb };
  setTimeout(() => {
    const ta = document.querySelector('.code-box');
    if (ta) {
      const setter = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set;
      setter.call(ta, '4805309\nSTARS-016\n042517-422\nABP_919');
      ta.dispatchEvent(new Event('input', { bubbles: true }));
    }
    const first = document.querySelector('.work-row');
    if (first) first.click();
  }, 600);
})();
</script>
"""
out = src.replace(
    "default-src 'self'; style-src 'self' 'unsafe-inline';",
    "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline';"
).replace('<script type="module"', MOCK + '    <script type="module"')
with open(os.path.join(DIST, "preview.html"), "w", encoding="utf-8") as f:
    f.write(out)
print("wrote", os.path.join(DIST, "preview.html"))
