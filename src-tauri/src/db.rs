use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::{Duration, Local};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};

use crate::parse::{split_authors, AUTHOR_SEP, UNKNOWN_AUTHOR};
use crate::types::{AuthorCount, Filter, QueryResult, Stats, WorkRow, WorkSnapshot};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS works (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    code       TEXT NOT NULL UNIQUE,
    author     TEXT NOT NULL DEFAULT '未标注',
    done       INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT '',
    done_at    TEXT
);
CREATE INDEX IF NOT EXISTS idx_works_author ON works(author);
CREATE INDEX IF NOT EXISTS idx_works_done   ON works(done);
CREATE TABLE IF NOT EXISTS work_authors (
    work_id INTEGER NOT NULL,
    author  TEXT NOT NULL,
    PRIMARY KEY (work_id, author)
);
CREATE INDEX IF NOT EXISTS idx_wa_author ON work_authors(author);
CREATE TABLE IF NOT EXISTS meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
";

pub fn now_str() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

#[allow(dead_code)]
pub fn short_time(s: &Option<String>) -> String {
    match s {
        Some(v) if v.len() >= 16 => {
            // "YYYY-MM-DD HH:MM:SS" -> "MM-DD HH:MM" (前端再按需格式化)
            v[5..16].to_string()
        }
        Some(v) => v.clone(),
        None => String::new(),
    }
}

pub struct Db {
    pub conn: Connection,
    pub path: std::path::PathBuf,
}

#[derive(Debug, Clone)]
pub struct ExistingInfo {
    pub code: String,
    pub author: String,
    pub done: bool,
}

impl Db {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("无法创建数据库目录：{}", e))?;
        }
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
        ).map_err(|e| format!("无法打开数据库：{}", e))?;
        conn.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA busy_timeout=5000;")
            .map_err(|e| format!("数据库初始化失败：{}", e))?;
        conn.execute_batch(SCHEMA).map_err(|e| format!("建表失败：{}", e))?;
        let mut db = Self { conn, path: path.to_path_buf() };
        db.migrate()?;
        db.init_meta()?;
        Ok(db)
    }

    /// 旧库迁移：仅补建缺失的 work_authors 索引行，绝不把已移除的合作者加回来
    fn migrate(&mut self) -> Result<(), String> {
        let missing: Vec<(i64, String)> = self.conn.prepare(
            "SELECT w.id, w.author FROM works w
             WHERE NOT EXISTS (SELECT 1 FROM work_authors wa WHERE wa.work_id = w.id)"
        ).map_err(|e| e.to_string())?
         .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
         .map_err(|e| e.to_string())?
         .collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        for (id, author) in missing {
            let authors = split_authors(&author);
            let authors = if authors.is_empty() { vec![UNKNOWN_AUTHOR.to_string()] } else { authors };
            for a in authors {
                tx.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1, ?2)",
                    params![id, a]).map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())
    }

    /// 匿名号只增不回头：用 meta.anon_max 持久化历史最大号
    fn init_meta(&self) -> Result<(), String> {
        self.conn.execute("INSERT OR IGNORE INTO meta (key, value) VALUES ('anon_max', '0')", [])
            .map_err(|e| e.to_string())?;
        let stored: i64 = self.conn.query_row("SELECT CAST(value AS INTEGER) FROM meta WHERE key='anon_max'",
            [], |r| r.get(0)).unwrap_or(0);
        let mut max_n = stored;
        for s in self.conn.prepare("SELECT author FROM work_authors UNION SELECT author FROM works")
            .map_err(|e| e.to_string())?
            .query_map([], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?
            .flatten()
        {
            if let Some(n) = s.strip_prefix("匿名").and_then(|x| x.parse::<i64>().ok()) {
                max_n = max_n.max(n);
            }
        }
        self.conn.execute("UPDATE meta SET value = ?1 WHERE key='anon_max'", params![max_n])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// 用于原子替换前临时占位，不锁任何磁盘文件
    pub fn empty() -> Self {
        let conn = Connection::open_in_memory().expect("memory sqlite");
        conn.execute_batch(SCHEMA).expect("memory schema");
        Self { conn, path: PathBuf::from(":memory:") }
    }

    pub fn next_anonymous(&self) -> String {
        let max_n: i64 = self.conn.query_row(
            "SELECT CAST(value AS INTEGER) FROM meta WHERE key='anon_max'", [], |r| r.get(0)
        ).unwrap_or(0);
        format!("匿名{}", max_n + 1)
    }

    #[allow(dead_code)]
    pub fn reserve_anonymous(&mut self) -> Result<String, String> {
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        let max_n: i64 = tx.query_row(
            "SELECT CAST(value AS INTEGER) FROM meta WHERE key='anon_max'", [], |r| r.get(0)
        ).unwrap_or(0);
        let next = max_n + 1;
        tx.execute("UPDATE meta SET value = ?1 WHERE key='anon_max'", params![next])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(format!("匿名{}", next))
    }

    pub fn bump_anonymous_to(&self, name: &str) -> Result<(), String> {
        if let Some(n) = name.strip_prefix("匿名").and_then(|x| x.parse::<i64>().ok()) {
            self.conn.execute("UPDATE meta SET value = MAX(CAST(value AS INTEGER), ?1) WHERE key='anon_max'",
                params![n]).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn all_codes(&self) -> HashMap<String, Vec<ExistingInfo>> {
        let mut map: HashMap<String, Vec<ExistingInfo>> = HashMap::new();
        if let Ok(mut stmt) = self.conn.prepare("SELECT code, author, done FROM works") {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))
            }) {
                for row in rows.flatten() {
                    map.entry(row.0.to_lowercase()).or_default().push(ExistingInfo {
                        code: row.0,
                        author: row.1,
                        done: row.2 != 0,
                    });
                }
            }
        }
        map
    }

    pub fn stats(&self) -> Stats {
        let total: i64 = self.conn.query_row("SELECT count(*) FROM works", [], |r| r.get(0)).unwrap_or(0);
        let pending: i64 = self.conn.query_row("SELECT count(*) FROM works WHERE done=0", [], |r| r.get(0)).unwrap_or(0);
        let authors: i64 = self.conn.query_row("SELECT count(DISTINCT author) FROM work_authors", [], |r| r.get(0)).unwrap_or(0);
        Stats { total, pending, done: total - pending, authors }
    }

    pub fn authors(&self) -> Vec<AuthorCount> {
        self.conn.prepare(
            "SELECT author, count(*) FROM work_authors GROUP BY author ORDER BY author COLLATE NOCASE"
        ).ok().and_then(|mut s| s.query_map([], |r| {
            Ok(AuthorCount { author: r.get(0)?, count: r.get(1)? })
        }).ok().map(|rows| rows.flatten().collect())).unwrap_or_default()
    }

    pub fn author_exists(&self, author: &str) -> bool {
        self.conn.query_row("SELECT 1 FROM work_authors WHERE author = ?1 LIMIT 1", params![author], |_| Ok(()))
            .optional().unwrap_or(None).is_some()
    }

    fn row_from_stmt(r: &rusqlite::Row) -> rusqlite::Result<WorkRow> {
        Ok(WorkRow {
            id: r.get(0)?,
            author: r.get(1)?,
            code: r.get(2)?,
            done: r.get::<_, i64>(3)? != 0,
            created_at: r.get(4)?,
            done_at: r.get(5)?,
        })
    }

    pub fn get_row(&self, id: i64) -> Result<WorkRow, String> {
        self.conn.query_row(
            "SELECT id, author, code, done, created_at, done_at FROM works WHERE id=?1",
            params![id], Self::row_from_stmt
        ).map_err(|e| e.to_string())
    }

    pub fn get_authors_of(&self, id: i64) -> Vec<String> {
        self.conn.prepare("SELECT author FROM work_authors WHERE work_id=?1 ORDER BY author")
            .ok().and_then(|mut s| s.query_map(params![id], |r| r.get::<_, String>(0)).ok()
                .map(|rows| rows.flatten().collect())).unwrap_or_default()
    }

    pub fn get_snapshot(&self, id: i64) -> Result<WorkSnapshot, String> {
        let row = self.get_row(id)?;
        Ok(WorkSnapshot {
            id: row.id, code: row.code, author: row.author, done: row.done,
            created_at: row.created_at, done_at: row.done_at,
            authors: self.get_authors_of(id),
        })
    }

    pub fn query(&self, filter: &Filter) -> QueryResult {
        let (where_sql, binds) = self.build_where_checked(filter);
        let sql = format!("SELECT id, author, code, done, created_at, done_at FROM works{}", where_sql);
        let mut rows: Vec<WorkRow> = {
            let mut stmt = match self.conn.prepare(&sql) {
                Ok(s) => s,
                Err(_) => return QueryResult {
                    rows: Vec::new(), stats: self.stats(), authors: self.authors(),
                    filter_subtotal: 0, author_subtotal: 0,
                },
            };
            let params: Vec<&dyn rusqlite::ToSql> = binds.iter().map(|s| s as &dyn rusqlite::ToSql).collect();
            stmt.query_map(params.as_slice(), Self::row_from_stmt).ok()
                .map(|it| it.flatten().collect()).unwrap_or_default()
        };
        sort_rows(&mut rows, filter);
        let stats = self.stats();
        let authors = self.authors();
        let filter_subtotal = rows.len() as i64;
        let author_subtotal = {
            let au = filter.author.trim();
            if au.is_empty() || au == "全部作者" {
                filter_subtotal
            } else if self.author_exists(au) {
                self.conn.query_row(
                    "SELECT count(*) FROM work_authors WHERE author=?1", params![au], |r| r.get(0)
                ).unwrap_or(0)
            } else {
                self.conn.query_row(
                    "SELECT count(DISTINCT work_id) FROM work_authors WHERE instr(lower(author), lower(?1))>0",
                    params![au], |r| r.get(0)
                ).unwrap_or(0)
            }
        };
        QueryResult { rows, stats, authors, filter_subtotal, author_subtotal }
    }

    fn build_where_checked(&self, filter: &Filter) -> (String, Vec<String>) {
        let mut clauses: Vec<String> = Vec::new();
        let mut binds: Vec<String> = Vec::new();
        match filter.scope.as_str() {
            "待下载" => clauses.push("works.done=0".into()),
            "已下载" => clauses.push("works.done=1".into()),
            "今天录入" => {
                let today = format!("{} 00:00:00", Local::now().format("%Y-%m-%d"));
                clauses.push("works.created_at >= ?".into());
                binds.push(today);
            }
            "最近7天录入" => {
                let since = (Local::now() - Duration::days(7)).format("%Y-%m-%d %H:%M:%S").to_string();
                clauses.push("works.created_at >= ?".into());
                binds.push(since);
            }
            "最近标记" => {
                let since = (Local::now() - Duration::days(7)).format("%Y-%m-%d %H:%M:%S").to_string();
                clauses.push("works.done_at >= ?".into());
                binds.push(since);
            }
            _ => {}
        }
        let kw = filter.keyword.trim();
        if !kw.is_empty() {
            clauses.push("(instr(lower(works.author), lower(?))>0 OR instr(lower(works.code), lower(?))>0)".into());
            binds.push(kw.to_string());
            binds.push(kw.to_string());
        }
        let au = filter.author.trim();
        if !au.is_empty() && au != "全部作者" {
            if self.author_exists(au) {
                clauses.push("EXISTS (SELECT 1 FROM work_authors wa WHERE wa.work_id=works.id AND wa.author=?)".into());
                binds.push(au.to_string());
            } else {
                clauses.push("EXISTS (SELECT 1 FROM work_authors wa WHERE wa.work_id=works.id AND instr(lower(wa.author), lower(?))>0)".into());
                binds.push(au.to_string());
            }
        }
        let where_sql = if clauses.is_empty() { String::new() } else {
            format!(" WHERE {}", clauses.join(" AND "))
        };
        (where_sql, binds)
    }

    #[allow(dead_code)]
    pub fn insert_work(
        &self, code: &str, authors: &[String], done: bool,
        created_at: &str, done_at: Option<&str>, explicit_id: Option<i64>,
    ) -> Result<i64, String> {
        let author_display = if authors.is_empty() { UNKNOWN_AUTHOR.to_string() } else { authors.join(AUTHOR_SEP) };
        let id = if let Some(id) = explicit_id {
            self.conn.execute(
                "INSERT INTO works (id, code, author, done, created_at, done_at) VALUES (?1,?2,?3,?4,?5,?6)",
                params![id, code, author_display, done as i64, created_at, done_at],
            ).map_err(|e| e.to_string())?;
            id
        } else {
            self.conn.execute(
                "INSERT INTO works (code, author, done, created_at, done_at) VALUES (?1,?2,?3,?4,?5)",
                params![code, author_display, done as i64, created_at, done_at],
            ).map_err(|e| e.to_string())?;
            self.conn.last_insert_rowid()
        };
        for a in authors {
            self.conn.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)",
                params![id, a]).map_err(|e| e.to_string())?;
        }
        Ok(id)
    }

    pub fn set_work_authors(&self, id: i64, authors: &[String]) -> Result<(), String> {
        let display = if authors.is_empty() { UNKNOWN_AUTHOR.to_string() } else { authors.join(AUTHOR_SEP) };
        self.conn.execute("UPDATE works SET author=?1 WHERE id=?2", params![display, id])
            .map_err(|e| e.to_string())?;
        self.conn.execute("DELETE FROM work_authors WHERE work_id=?1", params![id])
            .map_err(|e| e.to_string())?;
        for a in authors {
            self.conn.execute("INSERT OR IGNORE INTO work_authors (work_id, author) VALUES (?1,?2)",
                params![id, a]).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// 按映射替换某作品中的作者，保持显示串原有顺序并去重
    pub fn replace_author_in_display(&self, id: i64, mapping: &HashMap<String, String>) -> Result<(), String> {
        let old_display: String = self.conn.query_row(
            "SELECT author FROM works WHERE id=?1", params![id], |r| r.get(0)
        ).map_err(|e| e.to_string())?;
        let mut new_display = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for part in split_authors(&old_display) {
            let target = mapping.get(&part).cloned().unwrap_or(part);
            if seen.insert(target.clone()) {
                new_display.push(target);
            }
        }
        let display = if new_display.is_empty() { UNKNOWN_AUTHOR.to_string() } else { new_display.join(AUTHOR_SEP) };
        self.conn.execute("UPDATE works SET author=?1 WHERE id=?2", params![display, id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_done(&mut self, ids: &[i64], done: bool) -> Result<Vec<WorkRow>, String> {
        let t = now_str();
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        let mut changed = Vec::new();
        for &id in ids {
            if done {
                tx.execute("UPDATE works SET done=1, done_at=?1 WHERE id=?2", params![t, id])
                    .map_err(|e| e.to_string())?;
            } else {
                tx.execute("UPDATE works SET done=0, done_at=NULL WHERE id=?1", params![id])
                    .map_err(|e| e.to_string())?;
            }
            let row = tx.query_row(
                "SELECT id, author, code, done, created_at, done_at FROM works WHERE id=?1",
                params![id], Self::row_from_stmt,
            ).ok();
            if let Some(r) = row { changed.push(r); }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(changed)
    }

    pub fn ids_for_filter(&self, filter: &Filter) -> Vec<i64> {
        let (where_sql, binds) = self.build_where_checked(filter);
        let sql = format!("SELECT id FROM works{}", where_sql);
        let mut stmt = match self.conn.prepare(&sql) { Ok(s) => s, Err(_) => return Vec::new() };
        let params: Vec<&dyn rusqlite::ToSql> = binds.iter().map(|s| s as &dyn rusqlite::ToSql).collect();
        stmt.query_map(params.as_slice(), |r| r.get(0)).ok()
            .map(|it| it.flatten().collect()).unwrap_or_default()
    }

    pub fn unknown_works(&self, keyword: &str, date_prefix: &str) -> Vec<WorkRow> {
        let kw = keyword.trim();
        let dp = date_prefix.trim();
        let sql = format!(
            "SELECT id, author, code, done, created_at, done_at FROM works
             WHERE author=?1 AND (?2='' OR instr(lower(code), lower(?2))>0)
             AND (?3='' OR substr(created_at,1,?4)=?3)
             ORDER BY created_at DESC, id DESC"
        );
        let len = dp.chars().count() as i64;
        let mut stmt = match self.conn.prepare(&sql) { Ok(s) => s, Err(_) => return Vec::new() };
        stmt.query_map(params![UNKNOWN_AUTHOR, kw, dp, len], Self::row_from_stmt).ok()
            .map(|it| it.flatten().collect()).unwrap_or_default()
    }
}

fn numeric_code_key(code: &str) -> (u8, usize, String, String) {
    if !code.is_empty() && code.chars().all(|c| c.is_ascii_digit()) {
        let trimmed = code.trim_start_matches('0');
        let norm = if trimmed.is_empty() { "0" } else { trimmed };
        (0, norm.len(), norm.to_string(), String::new())
    } else {
        (1, 0, String::new(), code.to_lowercase())
    }
}

pub fn sort_rows(rows: &mut Vec<WorkRow>, filter: &Filter) {
    let desc = filter.sort_dir.eq_ignore_ascii_case("desc");
    match filter.sort_col.as_str() {
        "author" => rows.sort_by(|a, b| {
            let x = a.author.to_lowercase(); let y = b.author.to_lowercase();
            x.cmp(&y).then_with(|| a.author.cmp(&b.author)).then_with(|| a.id.cmp(&b.id))
        }),
        "code" => rows.sort_by(|a, b| numeric_code_key(&a.code).cmp(&numeric_code_key(&b.code)).then_with(|| a.id.cmp(&b.id))),
        "done" => rows.sort_by(|a, b| {
            let da = a.done_at.clone().unwrap_or_default();
            let db = b.done_at.clone().unwrap_or_default();
            da.cmp(&db).then_with(|| a.id.cmp(&b.id))
        }),
        _ => rows.sort_by(|a, b| a.created_at.cmp(&b.created_at).then_with(|| a.id.cmp(&b.id))),
    }
    if desc && filter.sort_col == "code" {
        // 数字永远优先，降序时仅在各分组内部反转
        let mut numeric = Vec::new();
        let mut other = Vec::new();
        for r in rows.drain(..) {
            if numeric_code_key(&r.code).0 == 0 { numeric.push(r); } else { other.push(r); }
        }
        numeric.reverse();
        other.reverse();
        rows.extend(numeric);
        rows.extend(other);
    } else if desc {
        rows.reverse();
    }
}
