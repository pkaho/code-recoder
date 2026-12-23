use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use rusqlite::params;

use crate::backup::{atomic_replace, copy_backup, list_backups, unique_backup_path};
use crate::clipboard::set_clipboard_text;
use crate::config::{append_error_log, push_history, Config, DEFAULT_THEME, THEMES};
use crate::db::{now_str, Db, ExistingInfo};
use crate::parse::{
    is_similar_code, join_authors, normalize_code, parse_batch, split_authors, UNKNOWN_AUTHOR,
};
use crate::types::{
    BackupInfo, CopyItem, CopyResult, Filter, HistoryEntry, ImportPreview, InitData, LastCopy,
    ParsedItem, PreviewResult, QueryResult, SimilarHit, UndoResult, WorkRow, WorkSnapshot, WriteResult,
};

pub enum UndoOp {
    Write { ids: Vec<i64>, author_display: String },
    Delete { snapshots: Vec<WorkSnapshot> },
    Backfill { before: Vec<(i64, String)> },
}

pub struct Inner {
    pub db: Db,
    pub config: Config,
    pub app_dir: PathBuf,
    pub undo: Option<UndoOp>,
    pub last_copy: Option<LastCopy>,
    pub history: Vec<HistoryEntry>,
}

pub struct AppState {
    pub inner: Mutex<Inner>,
}

impl AppState {
    pub fn bootstrap() -> Result<Self, String> {
        let app_dir = crate::config::script_dir();
        let config = Config::load(&app_dir);
        let db = Db::open(&config.db_path)?;
        let mut history = Vec::new();
        push_history(&mut history, "启动", config.db_path.to_string_lossy().to_string());
        Ok(Self { inner: Mutex::new(Inner { db, config, app_dir, undo: None, last_copy: None, history }) })
    }

    #[cfg(test)]
    pub fn for_dir(app_dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(app_dir).map_err(|e| e.to_string())?;
        let config = Config::load(app_dir);
        let db = Db::open(&config.db_path)?;
        Ok(Self { inner: Mutex::new(Inner {
            db, config, app_dir: app_dir.to_path_buf(), undo: None, last_copy: None, history: Vec::new(),
        }) })
    }

    fn init_data(inner: &Inner) -> InitData {
        InitData {
            db_path: inner.config.db_path.to_string_lossy().to_string(),
            app_dir: inner.app_dir.to_string_lossy().to_string(),
            author: inner.config.author.clone(),
            theme: inner.config.theme.clone(),
            recent_dbs: inner.config.recent_dbs.iter().map(|p| p.to_string_lossy().to_string()).collect(),
            stats: inner.db.stats(),
            history: inner.history.clone(),
        }
    }
}

fn fmt_exists_author(infos: &[ExistingInfo]) -> String {
    let names: Vec<&str> = infos.iter().map(|i| i.author.as_str()).collect();
    let mut s = names.join("、");
    if infos.iter().any(|i| i.done) {
        s.push_str("·已下载");
    }
    s
}

fn evaluate(
    db: &Db,
    entries: Vec<(String, String)>,
) -> (Vec<ParsedItem>, Vec<SimilarHit>, usize) {
    let map = db.all_codes();
    let mut items = Vec::new();
    let mut similar_hits = Vec::new();
    let mut existing_count = 0;
    for (author, code) in entries {
        let key = code.to_lowercase();
        if let Some(infos) = map.get(&key) {
            existing_count += 1;
            items.push(ParsedItem {
                author, code, status: "exists".into(),
                exists_author: Some(fmt_exists_author(infos)),
                exists_done: Some(infos.iter().any(|i| i.done)),
                similar_to: None,
            });
            continue;
        }
        let mut hit: Option<&ExistingInfo> = None;
        for (k, infos) in &map {
            if k.len().abs_diff(key.len()) > 1 {
                continue;
            }
            if let Some(info) = infos.iter().find(|i| is_similar_code(&code, &i.code)) {
                hit = Some(info);
                break;
            }
        }
        if let Some(info) = hit {
            similar_hits.push(SimilarHit {
                new_code: code.clone(),
                existing_code: info.code.clone(),
                author: info.author.clone(),
                done: info.done,
            });
            items.push(ParsedItem {
                author, code, status: "similar".into(),
                exists_author: None, exists_done: None,
                similar_to: Some(info.code.clone()),
            });
        } else {
            items.push(ParsedItem {
                author, code, status: "new".into(),
                exists_author: None, exists_done: None, similar_to: None,
            });
        }
    }
    (items, similar_hits, existing_count)
}

fn perform_write(
    db: &mut Db,
    entries: Vec<(String, String)>,
    allow_similar: bool,
    underscore_fixed: usize,
) -> Result<WriteResult, String> {
    let (evaluated, similar, existing) = evaluate(db, entries);
    let writable: Vec<&ParsedItem> = evaluated.iter().filter(|i| i.status != "exists").collect();
    if !allow_similar && !similar.is_empty() {
        return Ok(WriteResult {
            written: 0, skipped: existing, skipped_details: Vec::new(), ids: Vec::new(),
            author_display: String::new(), status_text: String::new(),
            new_author_box: None, underscore_fixed, needs_similar_confirm: true, similar,
        });
    }
    let mut map = db.all_codes();
    let mut ids = Vec::new();
    let mut skipped_details: Vec<String> = evaluated.iter()
        .filter(|i| i.status == "exists")
        .map(|i| format!("{}（{}）", i.code, i.exists_author.clone().unwrap_or_default()))
        .collect();
    let mut skipped = existing;
    let t = now_str();
    let tx = db.conn.transaction().map_err(|e| e.to_string())?;
    for item in writable {
        let key = item.code.to_lowercase();
        if map.contains_key(&key) {
            skipped += 1;
            let info = fmt_exists_author(&map[&key]);
            skipped_details.push(format!("{}（{}）", item.code, info));
            continue;
        }
        let authors = split_authors(&item.author);
        let display = if authors.is_empty() { UNKNOWN_AUTHOR.to_string() } else { join_authors(&authors) };
        tx.execute("INSERT INTO works (code, author, done, created_at, done_at) VALUES (?1,?2,0,?3,NULL)",
            params![item.code, display, t]).map_err(|e| e.to_string())?;
        let id = tx.last_insert_rowid();
        for a in &authors {
            tx.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)",
                params![id, a]).map_err(|e| e.to_string())?;
        }
        map.entry(key).or_default().push(ExistingInfo {
            code: item.code.clone(), author: display.clone(), done: false,
        });
        ids.push(id);
    }
    tx.commit().map_err(|e| e.to_string())?;
    let author_set: Vec<String> = evaluated.iter()
        .filter(|i| i.status != "exists")
        .map(|i| i.author.clone())
        .collect::<HashSet<_>>().into_iter().collect();
    let author_display = if author_set.len() == 1 { author_set[0].clone() }
        else if author_set.len() > 1 { "多位作者".into() } else { String::new() };
    let codes: Vec<String> = evaluated.iter().filter(|i| ids.len() <= 20 && i.status != "exists")
        .map(|i| i.code.clone()).collect();
    let code_preview = if codes.len() > 20 {
        format!("{}…", codes[..20].join("、"))
    } else {
        codes.join("、")
    };
    let mut status_text = format!("『{}』写入 {} 条：{}", author_display, ids.len(), code_preview);
    if skipped > 0 {
        status_text.push_str(&format!("（跳过 {} 条已存在）", skipped));
    }
    if !ids.is_empty() {
        status_text.push_str(" · Ctrl+Z 可撤销本次写入");
    }
    Ok(WriteResult {
        written: ids.len(), skipped, skipped_details, ids, author_display,
        status_text, new_author_box: None, underscore_fixed,
        needs_similar_confirm: false, similar,
    })
}

// ---------------------------------------------------------------------------
// Public command implementations
// ---------------------------------------------------------------------------

pub fn bootstrap() -> Result<InitData, String> {
    let st = AppState::bootstrap()?;
    let inner = st.inner.lock();
    Ok(AppState::init_data(&inner))
}

pub fn query_works(state: &AppState, filter: Filter) -> QueryResult {
    state.inner.lock().db.query(&filter)
}

pub fn preview_input(state: &AppState, text: String, author: String) -> PreviewResult {
    let inner = state.inner.lock();
    let next_anon = inner.db.next_anonymous();
    let parsed = parse_batch(&text, &author, &next_anon);
    let entries: Vec<(String, String)> = parsed.items.clone();
    let (items, similar, existing) = evaluate(&inner.db, entries);
    let writable = items.iter().filter(|i| i.status != "exists").count();
    let mode_label = match parsed.mode.as_str() {
        "first_line" => "智能识别：首行作者 · 作者来自代码框首行".to_string(),
        "section" => "智能识别：分段作者 · 每个作者行作用于其后的代码".to_string(),
        "per_line" => "智能识别：每行作者+代码 · 作者来自各行（作者框兜底）".to_string(),
        _ => match &parsed.default_anonymous {
            Some(anon) => format!("智能识别：纯代码 · 多条未填作者，将记为『{}』", anon),
            None => "智能识别：纯代码 · 作者来自作者框".to_string(),
        },
    };
    PreviewResult {
        mode: parsed.mode, mode_label, items, writable, existing, similar,
        underscore_fixed: parsed.underscore_fixed,
        default_anonymous: parsed.default_anonymous,
        ignored_tokens: parsed.ignored_tokens,
    }
}

pub fn write_input(
    state: &AppState, text: String, author: String, allow_similar: bool,
) -> Result<WriteResult, String> {
    let mut inner = state.inner.lock();
    let next_anon = inner.db.next_anonymous();
    let parsed = parse_batch(&text, &author, &next_anon);
    let entries: Vec<(String, String)> = parsed.items.clone();
    let mut result = perform_write(&mut inner.db, entries, allow_similar, parsed.underscore_fixed)?;
    if result.needs_similar_confirm || result.ids.is_empty() {
        return Ok(result);
    }
    // 自动分配的匿名号也要持久化，保证连续两批递增但不回填作者框/配置
    if let Some(ref anon) = parsed.default_anonymous {
        inner.db.bump_anonymous_to(anon)?;
    }
    // 作者框是单一匿名号且识别为纯代码且写入成功 → 自动跳到下一个号并写配置
    if parsed.mode == "pure" && parsed.author_box_is_single_anonymous {
        inner.db.bump_anonymous_to(&parsed.author_box)?;
        let next = inner.db.next_anonymous();
        inner.config.author = next.clone();
        inner.config.save(&inner.app_dir).map_err(|e| e.to_string())?;
        result.new_author_box = Some(next);
    }
    inner.undo = Some(UndoOp::Write {
        ids: result.ids.clone(),
        author_display: result.author_display.clone(),
    });
    push_history(&mut inner.history, "写入", &result.status_text);
    Ok(result)
}

pub fn next_anonymous(state: &AppState) -> String {
    state.inner.lock().db.next_anonymous()
}

pub fn toggle_done(state: &AppState, ids: Vec<i64>, done: bool) -> Result<Vec<WorkRow>, String> {
    let mut inner = state.inner.lock();
    let rows = inner.db.set_done(&ids, done)?;
    push_history(&mut inner.history, if done { "标记已下载" } else { "恢复待下载" },
        &format!("{} 条", rows.len()));
    Ok(rows)
}

pub fn set_page_done(state: &AppState, filter: Filter, done: bool) -> Result<usize, String> {
    let mut inner = state.inner.lock();
    let ids = inner.db.ids_for_filter(&filter);
    let rows = inner.db.set_done(&ids, done)?;
    push_history(&mut inner.history, if done { "本页全部已下载" } else { "本页全部待下载" },
        &format!("{} 条", rows.len()));
    Ok(rows.len())
}

pub fn copy_codes(
    state: &AppState, ids: Option<Vec<i64>>, filter: Option<Filter>,
    separator: String, with_author: bool, mark_done: bool,
) -> Result<CopyResult, String> {
    let mut inner = state.inner.lock();
    let rows: Vec<WorkRow> = match ids {
        Some(list) => {
            let mut v = Vec::new();
            for id in list {
                if let Ok(r) = inner.db.get_row(id) { v.push(r); }
            }
            v
        }
        None => inner.db.query(&filter.unwrap_or_default()).rows,
    };
    if rows.is_empty() {
        return Err("没有可复制的作品".into());
    }
    let sep = match separator.as_str() {
        "逗号" => ",",
        "空格" => " ",
        _ => "\n",
    };
    let mut text = String::new();
    let mut items = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        if i > 0 { text.push_str(sep); }
        let piece = if with_author { format!("{} {}", r.author, r.code) } else { r.code.clone() };
        text.push_str(&piece);
        items.push(CopyItem { author: r.author.clone(), code: r.code.clone() });
    }
    // 顺序要求：先成功写系统剪贴板，再改数据库标记
    if !set_clipboard_text(&text) {
        return Err("写入系统剪贴板失败，未修改已下载标记".into());
    }
    let mark_ids: Vec<i64> = rows.iter().map(|r| r.id).collect();
    let marked = if mark_done {
        inner.db.set_done(&mark_ids, true)?.len()
    } else {
        0
    };
    inner.last_copy = Some(LastCopy {
        time: now_str(),
        count: items.len(),
        marked: mark_done,
        text: text.clone(),
        items,
    });
    push_history(&mut inner.history, "复制代码",
        &format!("{} 条{}{}", rows.len(), if mark_done { "，已标记" } else { "" },
            if with_author { "，带作者名" } else { "" }));
    Ok(CopyResult { text, count: rows.len(), marked, clipboard_ok: true })
}

pub fn get_last_copy(state: &AppState) -> Option<LastCopy> {
    state.inner.lock().last_copy.clone()
}

pub fn update_work(state: &AppState, id: i64, code: String, author: String) -> Result<WorkRow, String> {
    let mut inner = state.inner.lock();
    let (code, _) = normalize_code(&code);
    let authors = split_authors(&author);
    if authors.is_empty() {
        return Err("作者不能为空".into());
    }
    let old = inner.db.get_row(id)?;
    let map = inner.db.all_codes();
    for infos in map.values() {
        for info in infos {
            if info.code.to_lowercase() == code.to_lowercase() && info.code != old.code {
                return Err(format!("代码 {} 已存在（作者：{}）", code, fmt_exists_author(std::slice::from_ref(info))));
            }
        }
    }
    let display = join_authors(&authors);
    inner.db.conn.execute(
        "UPDATE works SET code=?1, author=?2 WHERE id=?3",
        params![code, display, id],
    ).map_err(|e| format!("代码已存在或写入失败：{}", e))?;
    inner.db.set_work_authors(id, &authors)?;
    let row = inner.db.get_row(id)?;
    push_history(&mut inner.history, "修改作品", format!("{} → {}（{}）", old.code, code, display));
    Ok(row)
}

pub fn replace_authors(state: &AppState, ids: Vec<i64>, author: String) -> Result<usize, String> {
    let mut inner = state.inner.lock();
    let authors = split_authors(&author);
    if authors.is_empty() {
        return Err("作者不能为空".into());
    }
    let tx = inner.db.conn.transaction().map_err(|e| e.to_string())?;
    let display = join_authors(&authors);
    let mut count = 0;
    for id in &ids {
        let n = tx.execute("UPDATE works SET author=?1 WHERE id=?2", params![display, id])
            .map_err(|e| e.to_string())?;
        if n > 0 {
            tx.execute("DELETE FROM work_authors WHERE work_id=?1", params![id]).map_err(|e| e.to_string())?;
            for a in &authors {
                tx.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)",
                    params![id, a]).map_err(|e| e.to_string())?;
            }
            count += 1;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    push_history(&mut inner.history, "整体改作者", format!("{} 条 → {}", count, display));
    Ok(count)
}

pub fn get_work_authors(state: &AppState, id: i64) -> Vec<String> {
    state.inner.lock().db.get_authors_of(id)
}

pub fn set_work_authors(state: &AppState, id: i64, authors: Vec<String>) -> Result<WorkRow, String> {
    let mut inner = state.inner.lock();
    let clean: Vec<String> = authors.iter().flat_map(|a| split_authors(a)).collect();
    if clean.is_empty() {
        return Err("至少保留一位作者".into());
    }
    inner.db.set_work_authors(id, &clean)?;
    let row = inner.db.get_row(id)?;
    push_history(&mut inner.history, "合作者", format!("{} → {}", row.code, row.author));
    Ok(row)
}

pub fn rename_author(state: &AppState, old: String, new_name: String) -> Result<usize, String> {
    let mut inner = state.inner.lock();
    let new_name = new_name.trim();
    if new_name.is_empty() || new_name == old {
        return Err("新作者名不能为空且需与原名不同".into());
    }
    let ids: Vec<i64> = inner.db.conn.prepare("SELECT work_id FROM work_authors WHERE author=?1")
        .map_err(|e| e.to_string())?
        .query_map(params![old], |r| r.get(0)).map_err(|e| e.to_string())?
        .flatten().collect();
    let tx = inner.db.conn.transaction().map_err(|e| e.to_string())?;
    let mut mapping = HashMap::new();
    mapping.insert(old.clone(), new_name.to_string());
    for id in &ids {
        tx.execute("DELETE FROM work_authors WHERE work_id=?1 AND author=?2", params![id, old])
            .map_err(|e| e.to_string())?;
        tx.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)", params![id, new_name])
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    for id in &ids {
        inner.db.replace_author_in_display(*id, &mapping)?;
    }
    inner.db.bump_anonymous_to(&new_name)?;
    push_history(&mut inner.history, "作者改名", format!("{} → {}（{} 条）", old, new_name, ids.len()));
    Ok(ids.len())
}

pub fn merge_authors(state: &AppState, olds: Vec<String>, target: String) -> Result<usize, String> {
    let mut inner = state.inner.lock();
    let target = target.trim().to_string();
    if target.is_empty() {
        return Err("目标作者不能为空".into());
    }
    let olds: Vec<String> = olds.into_iter().filter(|o| !o.trim().is_empty() && o.trim() != target).collect();
    if olds.is_empty() {
        return Err("请选择要合并的其他作者".into());
    }
    let mut ids = HashSet::new();
    let mut mapping = HashMap::new();
    for old in &olds {
        mapping.insert(old.clone(), target.clone());
        let found: Vec<i64> = inner.db.conn.prepare("SELECT work_id FROM work_authors WHERE author=?1")
            .map_err(|e| e.to_string())?
            .query_map(params![old], |r| r.get(0)).map_err(|e| e.to_string())?
            .flatten().collect();
        ids.extend(found);
    }
    let tx = inner.db.conn.transaction().map_err(|e| e.to_string())?;
    for old in &olds {
        tx.execute("DELETE FROM work_authors WHERE author=?1", params![old]).map_err(|e| e.to_string())?;
    }
    for id in &ids {
        tx.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)", params![id, target])
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    for id in &ids {
        inner.db.replace_author_in_display(*id, &mapping)?;
    }
    inner.db.bump_anonymous_to(&target)?;
    push_history(&mut inner.history, "合并作者", format!("{} 等 → {}（{} 条）", olds.join("、"), target, ids.len()));
    Ok(ids.len())
}

pub fn delete_works(state: &AppState, ids: Vec<i64>) -> Result<usize, String> {
    if ids.is_empty() {
        return Ok(0);
    }
    let mut inner = state.inner.lock();
    copy_backup(&inner.db.path, "删除前备份", None).map_err(|e| format!("删除前备份失败：{}", e))?;
    let mut snapshots = Vec::new();
    for &id in &ids {
        if let Ok(s) = inner.db.get_snapshot(id) {
            snapshots.push(s);
        }
    }
    let tx = inner.db.conn.transaction().map_err(|e| e.to_string())?;
    for s in &snapshots {
        let _ = tx.execute("DELETE FROM work_authors WHERE work_id=?1", params![s.id]);
        let _ = tx.execute("DELETE FROM works WHERE id=?1", params![s.id]);
    }
    tx.commit().map_err(|e| e.to_string())?;
    inner.undo = Some(UndoOp::Delete { snapshots: snapshots.clone() });
    push_history(&mut inner.history, "删除", format!("{} 条（已自动备份，可撤销）", snapshots.len()));
    Ok(snapshots.len())
}

pub fn undo_label(state: &AppState) -> Option<String> {
    let inner = state.inner.lock();
    match inner.undo {
        Some(UndoOp::Write { .. }) => Some("撤销写入".into()),
        Some(UndoOp::Delete { .. }) => Some("撤销删除".into()),
        Some(UndoOp::Backfill { .. }) => Some("撤销回填".into()),
        None => None,
    }
}

pub fn undo(state: &AppState) -> Result<UndoResult, String> {
    let mut inner = state.inner.lock();
    let op = inner.undo.take().ok_or_else(|| "没有可撤销的操作".to_string())?;
    match op {
        UndoOp::Write { ids, author_display } => {
            copy_backup(&inner.db.path, "撤销写入前备份", None)
                .map_err(|e| format!("撤销前备份失败：{}", e))?;
            let tx = inner.db.conn.transaction().map_err(|e| e.to_string())?;
            let mut n = 0;
            for id in &ids {
                let _ = tx.execute("DELETE FROM work_authors WHERE work_id=?1", params![id]);
                n += tx.execute("DELETE FROM works WHERE id=?1", params![id]).unwrap_or(0);
            }
            tx.commit().map_err(|e| e.to_string())?;
            let message = format!("已撤销『{}』写入的 {} 条记录（已备份）", author_display, n);
            push_history(&mut inner.history, "撤销写入", &message);
            Ok(UndoResult { label: "撤销写入".into(), count: n, skipped: 0, message })
        }
        UndoOp::Delete { snapshots } => {
            let existing = inner.db.all_codes();
            let tx = inner.db.conn.transaction().map_err(|e| e.to_string())?;
            let mut n = 0;
            let mut skipped = 0;
            for s in &snapshots {
                if existing.contains_key(&s.code.to_lowercase()) {
                    skipped += 1;
                    continue;
                }
                let done_at = s.done_at.as_deref();
                if tx.execute(
                    "INSERT INTO works (id, code, author, done, created_at, done_at) VALUES (?1,?2,?3,?4,?5,?6)",
                    params![s.id, s.code, s.author, s.done as i64, s.created_at, done_at],
                ).is_ok() {
                    for a in &s.authors {
                        let _ = tx.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)",
                            params![s.id, a]);
                    }
                    n += 1;
                } else {
                    skipped += 1;
                }
            }
            tx.commit().map_err(|e| e.to_string())?;
            let message = format!("已恢复 {} 条记录{}", n, if skipped > 0 { format!("，跳过 {} 条代码已被占用", skipped) } else { String::new() });
            push_history(&mut inner.history, "撤销删除", &message);
            Ok(UndoResult { label: "撤销删除".into(), count: n, skipped, message })
        }
        UndoOp::Backfill { before } => {
            let tx = inner.db.conn.transaction().map_err(|e| e.to_string())?;
            for (id, display) in &before {
                let authors = split_authors(display);
                let _ = tx.execute("UPDATE works SET author=?1 WHERE id=?2", params![display, id]);
                let _ = tx.execute("DELETE FROM work_authors WHERE work_id=?1", params![id]);
                for a in &authors {
                    let _ = tx.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)", params![id, a]);
                }
            }
            tx.commit().map_err(|e| e.to_string())?;
            let message = format!("已恢复 {} 条回填前的作者", before.len());
            push_history(&mut inner.history, "撤销回填", &message);
            Ok(UndoResult { label: "撤销回填".into(), count: before.len(), skipped: 0, message })
        }
    }
}

pub fn unknown_works(state: &AppState, keyword: String, date_prefix: String) -> Vec<WorkRow> {
    state.inner.lock().db.unknown_works(&keyword, &date_prefix)
}

pub fn backfill_unknown(state: &AppState, ids: Vec<i64>, author: String) -> Result<usize, String> {
    let mut inner = state.inner.lock();
    let authors = split_authors(&author);
    if authors.is_empty() {
        return Err("目标作者不能为空".into());
    }
    let display = join_authors(&authors);
    let mut before = Vec::new();
    for &id in &ids {
        if let Ok(row) = inner.db.get_row(id) {
            if row.author == UNKNOWN_AUTHOR {
                before.push((id, row.author));
            }
        }
    }
    let tx = inner.db.conn.transaction().map_err(|e| e.to_string())?;
    for (id, _) in &before {
        let _ = tx.execute("UPDATE works SET author=?1 WHERE id=?2", params![display, id]);
        let _ = tx.execute("DELETE FROM work_authors WHERE work_id=?1", params![id]);
        for a in &authors {
            let _ = tx.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)", params![id, a]);
        }
    }
    let n = before.len();
    tx.commit().map_err(|e| e.to_string())?;
    if n > 0 {
        inner.undo = Some(UndoOp::Backfill { before });
        push_history(&mut inner.history, "回填作者", format!("{} 条 → {}", n, display));
    }
    Ok(n)
}

pub fn preview_import(state: &AppState, path: String, fallback_author: String) -> ImportPreview {
    let bytes = match std::fs::read(&path) { Ok(b) => b, Err(_) => return ImportPreview {
        items: Vec::new(), writable: 0, existing: 0, similar: Vec::new(),
        underscore_fixed: 0, total_lines: 0, encoding: String::new(),
    }};
    let (text, encoding) = match String::from_utf8(bytes.clone()) {
        Ok(s) => (s, "UTF-8".to_string()),
        Err(_) => {
            let (cow, _, _) = encoding_rs::GBK.decode(&bytes);
            (cow.into_owned(), "GBK".to_string())
        }
    };
    let fallback = split_authors(&fallback_author);
    let fallback_display = if fallback.is_empty() { UNKNOWN_AUTHOR.to_string() } else { join_authors(&fallback) };
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut seen = HashSet::new();
    let mut underscore_fixed = 0;
    let mut total_lines = 0;
    for line in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        let line = line.trim_end();
        if line.trim().is_empty() { continue; }
        total_lines += 1;
        let (author_part, code_part) = match line.split_once('\t') {
            Some((a, c)) => (a.trim().to_string(), c.trim().to_string()),
            None => (String::new(), line.trim().to_string()),
        };
        let author = if author_part.is_empty() {
            fallback_display.clone()
        } else {
            let list = split_authors(&author_part);
            if list.is_empty() { fallback_display.clone() } else { join_authors(&list) }
        };
        let (code, fixed) = normalize_code(&code_part);
        if fixed { underscore_fixed += 1; }
        if code.is_empty() { continue; }
        if seen.insert(code.to_lowercase()) {
            entries.push((author, code));
        }
    }
    let inner = state.inner.lock();
    let (items, similar, existing) = evaluate(&inner.db, entries);
    let writable = items.iter().filter(|i| i.status != "exists").count();
    ImportPreview { items, writable, existing, similar, underscore_fixed, total_lines, encoding }
}

pub fn commit_import(state: &AppState, items: Vec<(String, String)>, allow_similar: bool) -> Result<WriteResult, String> {
    let mut inner = state.inner.lock();
    let mut seen = HashSet::new();
    let mut underscore_fixed = 0;
    let mut entries = Vec::new();
    for (author, raw_code) in items {
        let (code, fixed) = normalize_code(&raw_code);
        if fixed { underscore_fixed += 1; }
        if code.is_empty() || !seen.insert(code.to_lowercase()) { continue; }
        let a = split_authors(&author);
        let display = if a.is_empty() { UNKNOWN_AUTHOR.to_string() } else { join_authors(&a) };
        entries.push((display, code));
    }
    let result = perform_write(&mut inner.db, entries, allow_similar, underscore_fixed)?;
    if result.needs_similar_confirm || result.ids.is_empty() {
        return Ok(result);
    }
    inner.undo = Some(UndoOp::Write {
        ids: result.ids.clone(),
        author_display: result.author_display.clone(),
    });
    push_history(&mut inner.history, "导入清单", &result.status_text);
    Ok(result)
}

pub fn export_works(state: &AppState, scope: String, path: String) -> Result<usize, String> {
    let mut inner = state.inner.lock();
    let sql = if scope == "pending" {
        "SELECT author, code FROM works WHERE done=0 ORDER BY id"
    } else {
        "SELECT author, code FROM works ORDER BY id"
    };
    let rows: Vec<(String, String)> = {
        let mut stmt = inner.db.conn.prepare(sql).map_err(|e| e.to_string())?;
        let iter = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?;
        iter.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
    };
    let text: String = rows.iter().map(|(a, c)| format!("{}\t{}\n", a, c)).collect();
    std::fs::write(&path, text).map_err(|e| format!("导出失败：{}", e))?;
    push_history(&mut inner.history, "导出", format!("{} 条 → {}", rows.len(), Path::new(&path).file_name().and_then(|s| s.to_str()).unwrap_or("")));
    Ok(rows.len())
}

pub fn list_backups_cmd(state: &AppState) -> Vec<BackupInfo> {
    let inner = state.inner.lock();
    list_backups(&inner.db.path)
}

pub fn create_backup_cmd(state: &AppState, name: Option<String>) -> Result<String, String> {
    let mut inner = state.inner.lock();
    let path = copy_backup(&inner.db.path, "手动备份", name.as_deref())
        .map_err(|e| format!("备份失败：{}", e))?;
    push_history(&mut inner.history, "手动备份", path.file_name().and_then(|s| s.to_str()).unwrap_or(""));
    Ok(path.to_string_lossy().to_string())
}

pub fn restore_backup_cmd(state: &AppState, path: String) -> Result<usize, String> {
    let mut inner = state.inner.lock();
    let src = PathBuf::from(&path);
    if !src.is_file() {
        return Err("备份文件不存在".into());
    }
    // 校验备份可打开且含 works 表
    let total = {
        let check = rusqlite::Connection::open_with_flags(&src, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| format!("备份文件不是有效的 SQLite 数据库：{}", e))?;
        check.query_row("SELECT count(*) FROM works", [], |r| r.get::<_, i64>(0))
            .map_err(|e| format!("备份文件缺少 works 表：{}", e))?
    };
    copy_backup(&inner.db.path, "恢复前备份", None).map_err(|e| format!("恢复前备份失败：{}", e))?;
    let tmp = unique_backup_path(&inner.db.path, "恢复临时", None);
    std::fs::copy(&src, &tmp).map_err(|e| format!("复制备份失败：{}", e))?;
    // 关闭旧连接再原子替换（避免 Windows 文件锁）
    let old = std::mem::replace(&mut inner.db, Db::empty());
    drop(old);
    let target_path = inner.config.db_path.clone();
    atomic_replace(&target_path, &tmp).map_err(|e| {
        inner.db = Db::open(&target_path).unwrap_or_else(|_| Db::empty());
        format!("替换数据库失败：{}", e)
    })?;
    inner.db = Db::open(&inner.config.db_path)?;
    inner.undo = None;
    inner.last_copy = None;
    push_history(&mut inner.history, "恢复备份", format!("{} 条记录", total));
    Ok(total as usize)
}

pub fn switch_db(state: &AppState, path: String) -> Result<InitData, String> {
    let mut inner = state.inner.lock();
    let new_path = PathBuf::from(&path);
    // 先尝试打开新库，失败不改当前状态
    let new_db = Db::open(&new_path)?;
    let old_path = inner.config.db_path.clone();
    inner.config.push_recent(&old_path);
    inner.config.db_path = new_path;
    inner.config.save(&inner.app_dir).map_err(|e| e.to_string())?;
    inner.db = new_db;
    inner.undo = None;
    inner.last_copy = None;
    inner.history.clear();
    let current = inner.config.db_path.to_string_lossy().to_string();
    push_history(&mut inner.history, "切换数据库", current);
    Ok(AppState::init_data(&inner))
}

pub fn set_config_author(state: &AppState, author: String) -> Result<(), String> {
    let mut inner = state.inner.lock();
    inner.config.author = author;
    inner.config.save(&inner.app_dir).map_err(|e| e.to_string())
}

pub fn set_theme(state: &AppState, theme: String) -> Result<(), String> {
    let mut inner = state.inner.lock();
    if !THEMES.contains(&theme.as_str()) && theme != DEFAULT_THEME {
        return Err("未知主题".into());
    }
    inner.config.theme = theme;
    inner.config.save(&inner.app_dir).map_err(|e| e.to_string())
}

pub fn get_history(state: &AppState) -> Vec<HistoryEntry> {
    state.inner.lock().history.clone()
}

pub fn log_frontend_error(state: &AppState, message: String) {
    let mut inner = state.inner.lock();
    append_error_log(&inner.app_dir, &message);
    push_history(&mut inner.history, "异常", &message);
}

pub fn set_window_caption(window: &tauri::WebviewWindow, hex: &str) {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR};
        let color = parse_hex_colorref(hex);
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let _ = DwmSetWindowAttribute(HWND(hwnd.0), DWMWA_CAPTION_COLOR,
                    &color as *const u32 as *const std::ffi::c_void, std::mem::size_of::<u32>() as u32);
                let _ = DwmSetWindowAttribute(HWND(hwnd.0), DWMWA_BORDER_COLOR,
                    &color as *const u32 as *const std::ffi::c_void, std::mem::size_of::<u32>() as u32);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (window, hex);
}

#[cfg(windows)]
fn parse_hex_colorref(hex: &str) -> u32 {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 { return 0x00F6F7F9; }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(246);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(247);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(249);
    // COLORREF 为 0x00BBGGRR
    ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
}
