use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::types::BackupInfo;

fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d%H%M%S%3f").to_string()
}

/// 生成永不重名的备份路径（同秒多次也区分）
pub fn unique_backup_path(db_path: &Path, kind: &str, custom: Option<&str>) -> PathBuf {
    let stem = db_path.file_stem().and_then(|s| s.to_str()).unwrap_or("works");
    let dir = db_path.parent().unwrap_or_else(|| Path::new("."));
    let base = match custom.map(str::trim).filter(|s| !s.is_empty()) {
        Some(name) => {
            let safe: String = name.chars()
                .map(|c| if matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
                .collect();
            format!("{}.{}.{}", stem, kind, safe)
        }
        None => format!("{}.{}[{}]", stem, kind, stamp()),
    };
    let mut candidate = dir.join(&base);
    let mut n = 2;
    while candidate.exists() {
        candidate = dir.join(format!("{}-{}", base, n));
        n += 1;
    }
    candidate
}

pub fn copy_backup(db_path: &Path, kind: &str, custom: Option<&str>) -> std::io::Result<PathBuf> {
    let target = unique_backup_path(db_path, kind, custom);
    fs::copy(db_path, &target)?;
    Ok(target)
}

pub fn list_backups(db_path: &Path) -> Vec<BackupInfo> {
    let dir = match db_path.parent() { Some(d) => d, None => return Vec::new() };
    let stem = db_path.file_stem().and_then(|s| s.to_str()).unwrap_or("works");
    let prefix = format!("{}.", stem);
    let mut out = Vec::new();
    let entries = match fs::read_dir(dir) { Ok(e) => e, Err(_) => return out };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || path == db_path {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with(&prefix) || !name.contains("备份") {
            continue;
        }
        let meta = match entry.metadata() { Ok(m) => m, Err(_) => continue };
        let modified = meta.modified().ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .and_then(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0))
            .map(|dt| dt.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_default();
        let records = rusqlite::Connection::open_with_flags(
            &path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        ).ok().and_then(|c| c.query_row("SELECT count(*) FROM works", [], |r| r.get::<_, i64>(0)).ok());
        out.push(BackupInfo {
            name,
            path: path.to_string_lossy().to_string(),
            modified,
            size: meta.len(),
            records,
        });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.name.cmp(&a.name)));
    out
}

/// 原子替换数据库文件（Windows MoveFileExW REPLACE_EXISTING）
pub fn atomic_replace(target: &Path, source: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING};
        let to_wide = |s: &OsStr| -> Vec<u16> {
            s.encode_wide().chain(std::iter::once(0)).collect()
        };
        let src = to_wide(source.as_os_str());
        let dst = to_wide(target.as_os_str());
        unsafe {
            if MoveFileExW(
                windows::core::PCWSTR(src.as_ptr()),
                windows::core::PCWSTR(dst.as_ptr()),
                MOVEFILE_REPLACE_EXISTING,
            ).is_ok() {
                return Ok(());
            }
        }
        // 回退普通拷贝
        fs::copy(source, target)?;
        let _ = fs::remove_file(source);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        fs::copy(source, target)?;
        fs::remove_file(source)
    }
}
