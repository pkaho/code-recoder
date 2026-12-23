use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkRow {
    pub id: i64,
    pub author: String,
    pub code: String,
    pub done: bool,
    pub created_at: String,
    pub done_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Filter {
    pub keyword: String,
    pub author: String,
    pub scope: String,
    pub sort_col: String,
    pub sort_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    pub total: i64,
    pub pending: i64,
    pub done: i64,
    pub authors: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorCount {
    pub author: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub rows: Vec<WorkRow>,
    pub stats: Stats,
    pub authors: Vec<AuthorCount>,
    pub filter_subtotal: i64,
    pub author_subtotal: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitData {
    pub db_path: String,
    pub app_dir: String,
    pub author: String,
    pub theme: String,
    pub recent_dbs: Vec<String>,
    pub stats: Stats,
    pub history: Vec<HistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub time: String,
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedItem {
    pub author: String,
    pub code: String,
    pub status: String, // "new" | "exists" | "similar"
    pub exists_author: Option<String>,
    pub exists_done: Option<bool>,
    pub similar_to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarHit {
    pub new_code: String,
    pub existing_code: String,
    pub author: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewResult {
    pub mode: String,
    pub mode_label: String,
    pub items: Vec<ParsedItem>,
    pub writable: usize,
    pub existing: usize,
    pub similar: Vec<SimilarHit>,
    pub underscore_fixed: usize,
    pub default_anonymous: Option<String>,
    pub ignored_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WriteResult {
    pub written: usize,
    pub skipped: usize,
    pub skipped_details: Vec<String>,
    pub ids: Vec<i64>,
    pub author_display: String,
    pub status_text: String,
    pub new_author_box: Option<String>,
    pub underscore_fixed: usize,
    pub needs_similar_confirm: bool,
    pub similar: Vec<SimilarHit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopyResult {
    pub text: String,
    pub count: usize,
    pub marked: usize,
    pub clipboard_ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LastCopy {
    pub time: String,
    pub count: usize,
    pub marked: bool,
    pub text: String,
    pub items: Vec<CopyItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopyItem {
    pub author: String,
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndoResult {
    pub label: String,
    pub count: usize,
    pub skipped: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupInfo {
    pub name: String,
    pub path: String,
    pub modified: String,
    pub size: u64,
    pub records: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreview {
    pub items: Vec<ParsedItem>,
    pub writable: usize,
    pub existing: usize,
    pub similar: Vec<SimilarHit>,
    pub underscore_fixed: usize,
    pub total_lines: usize,
    pub encoding: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkSnapshot {
    pub id: i64,
    pub code: String,
    pub author: String,
    pub done: bool,
    pub created_at: String,
    pub done_at: Option<String>,
    pub authors: Vec<String>,
}
