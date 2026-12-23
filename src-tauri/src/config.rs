use std::fs;
use std::path::{Path, PathBuf};

use crate::types::HistoryEntry;

pub const DEFAULT_THEME: &str = "nord-light";
pub const THEMES: [&str; 14] = [
    "nord-light", "bootstrap-light", "catppuccin-light", "one-light",
    "solarized-light", "gruvbox-light", "minty-light",
    "nord-dark", "bootstrap-dark", "catppuccin-dark", "one-dark",
    "solarized-dark", "gruvbox-dark", "minty-dark",
];
pub const RECENT_LIMIT: usize = 8;

pub fn script_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("MCR_APP_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    #[cfg(debug_assertions)]
    {
        // Dev mode: keep data in project root rather than target/debug
        if let Ok(dir) = std::env::current_dir() {
            return dir;
        }
    }
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    exe.parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_path(app_dir: &Path) -> PathBuf {
    app_dir.join("config.txt")
}

pub fn default_db(app_dir: &Path) -> PathBuf {
    app_dir.join("works.db")
}

pub struct Config {
    pub db_path: PathBuf,
    pub author: String,
    pub theme: String,
    pub recent_dbs: Vec<PathBuf>,
}

impl Config {
    pub fn load(app_dir: &Path) -> Self {
        let path = config_path(app_dir);
        let text = fs::read_to_string(&path).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let get = |i: usize| lines.get(i).copied().unwrap_or("").trim().to_string();

        let raw_db = get(0);
        let mut db_path = if raw_db.is_empty() {
            default_db(app_dir)
        } else {
            PathBuf::from(&raw_db)
        };
        if !valid_db_path(&db_path) {
            // 路径失效：静默回退，不弹窗
            db_path = default_db(app_dir);
        }
        let author = get(1);
        let raw_theme = get(2);
        let theme = if THEMES.contains(&raw_theme.as_str()) {
            raw_theme
        } else {
            DEFAULT_THEME.to_string()
        };
        let mut recent_dbs: Vec<PathBuf> = Vec::new();
        for line in lines.iter().skip(3) {
            let s = line.trim();
            if s.is_empty() {
                continue;
            }
            let p = PathBuf::from(s);
            if p != db_path && valid_db_path(&p) && !recent_dbs.contains(&p) {
                recent_dbs.push(p);
            }
            if recent_dbs.len() >= RECENT_LIMIT {
                break;
            }
        }
        let cfg = Self { db_path, author, theme, recent_dbs };
        let _ = cfg.save(app_dir);
        cfg
    }

    pub fn save(&self, app_dir: &Path) -> std::io::Result<()> {
        let mut lines = Vec::new();
        lines.push(self.db_path.to_string_lossy().to_string());
        lines.push(self.author.clone());
        lines.push(self.theme.clone());
        for p in &self.recent_dbs {
            if p != &self.db_path && valid_db_path(p) {
                lines.push(p.to_string_lossy().to_string());
            }
        }
        let _ = fs::create_dir_all(app_dir);
        fs::write(config_path(app_dir), lines.join("\n") + "\n")
    }

    pub fn push_recent(&mut self, path: &Path) {
        if path == self.db_path || !valid_db_path(path) {
            return;
        }
        self.recent_dbs.retain(|p| p != path);
        self.recent_dbs.insert(0, path.to_path_buf());
        self.recent_dbs.truncate(RECENT_LIMIT);
    }
}

pub fn theme_caption(theme: &str) -> &'static str {
    match theme {
        "nord-light" => "#ECEFF4", "nord-dark" => "#262B36",
        "bootstrap-light" => "#F8F9FA", "bootstrap-dark" => "#1E2125",
        "catppuccin-light" => "#EFF1F5", "catppuccin-dark" => "#1E1E2E",
        "one-light" => "#FAFAFA", "one-dark" => "#282C34",
        "solarized-light" => "#FDF6E3", "solarized-dark" => "#002B36",
        "gruvbox-light" => "#FBF1C7", "gruvbox-dark" => "#282828",
        "minty-light" => "#F1F9F5", "minty-dark" => "#14221E",
        _ => "#ECEFF4",
    }
}

pub fn valid_db_path(p: &Path) -> bool {
    p.is_absolute() && p.is_file() && p.parent().map(|d| d.is_dir()).unwrap_or(false)
}

pub fn append_error_log(app_dir: &Path, message: &str) {
    let time = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    let line = format!("[{}] {}\n", time, message.replace('\r', " ").replace('\n', " "));
    let path = app_dir.join("download_tool_错误日志.txt");
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        use std::io::Write;
        let _ = f.write_all(line.as_bytes());
    }
}

pub fn push_history(history: &mut Vec<HistoryEntry>, label: impl AsRef<str>, detail: impl AsRef<str>) {
    let time = chrono::Local::now().format("%H:%M:%S").to_string();
    history.insert(0, HistoryEntry {
        time, label: label.as_ref().to_string(), detail: detail.as_ref().to_string(),
    });
    history.truncate(30);
}
