mod backup;
mod clipboard;
mod config;
mod db;
mod parse;
mod state;
mod types;
#[cfg(test)]
mod tests;

use tauri::{Manager, State};
use types::*;

#[tauri::command]
fn bootstrap() -> Result<InitData, String> {
    state::bootstrap()
}

#[tauri::command]
fn query_works(st: State<'_, state::AppState>, filter: Filter) -> Result<QueryResult, String> {
    Ok(state::query_works(&st, filter))
}

#[tauri::command]
fn preview_input(st: State<'_, state::AppState>, text: String, author: String) -> Result<PreviewResult, String> {
    Ok(state::preview_input(&st, text, author))
}

#[tauri::command]
fn write_input(
    st: State<'_, state::AppState>, text: String, author: String, allow_similar: bool,
) -> Result<WriteResult, String> {
    state::write_input(&st, text, author, allow_similar)
}

#[tauri::command]
fn next_anonymous(st: State<'_, state::AppState>) -> Result<String, String> {
    Ok(state::next_anonymous(&st))
}

#[tauri::command]
fn toggle_done(st: State<'_, state::AppState>, ids: Vec<i64>, done: bool) -> Result<Vec<WorkRow>, String> {
    state::toggle_done(&st, ids, done)
}

#[tauri::command]
fn set_page_done(st: State<'_, state::AppState>, filter: Filter, done: bool) -> Result<usize, String> {
    state::set_page_done(&st, filter, done)
}

#[tauri::command]
fn copy_codes(
    st: State<'_, state::AppState>, ids: Option<Vec<i64>>, filter: Option<Filter>,
    separator: String, with_author: bool, mark_done: bool,
) -> Result<CopyResult, String> {
    state::copy_codes(&st, ids, filter, separator, with_author, mark_done)
}

#[tauri::command]
fn get_last_copy(st: State<'_, state::AppState>) -> Result<Option<LastCopy>, String> {
    Ok(state::get_last_copy(&st))
}

#[tauri::command]
fn update_work(st: State<'_, state::AppState>, id: i64, code: String, author: String) -> Result<WorkRow, String> {
    state::update_work(&st, id, code, author)
}

#[tauri::command]
fn replace_authors(st: State<'_, state::AppState>, ids: Vec<i64>, author: String) -> Result<usize, String> {
    state::replace_authors(&st, ids, author)
}

#[tauri::command]
fn get_work_authors(st: State<'_, state::AppState>, id: i64) -> Result<Vec<String>, String> {
    Ok(state::get_work_authors(&st, id))
}

#[tauri::command]
fn set_work_authors(st: State<'_, state::AppState>, id: i64, authors: Vec<String>) -> Result<WorkRow, String> {
    state::set_work_authors(&st, id, authors)
}

#[tauri::command]
fn rename_author(st: State<'_, state::AppState>, old: String, new_name: String) -> Result<usize, String> {
    state::rename_author(&st, old, new_name)
}

#[tauri::command]
fn merge_authors(st: State<'_, state::AppState>, olds: Vec<String>, target: String) -> Result<usize, String> {
    state::merge_authors(&st, olds, target)
}

#[tauri::command]
fn delete_works(st: State<'_, state::AppState>, ids: Vec<i64>) -> Result<usize, String> {
    state::delete_works(&st, ids)
}

#[tauri::command]
fn undo_label(st: State<'_, state::AppState>) -> Result<Option<String>, String> {
    Ok(state::undo_label(&st))
}

#[tauri::command]
fn undo(st: State<'_, state::AppState>) -> Result<UndoResult, String> {
    state::undo(&st)
}

#[tauri::command]
fn unknown_works(st: State<'_, state::AppState>, keyword: String, date_prefix: String) -> Result<Vec<WorkRow>, String> {
    Ok(state::unknown_works(&st, keyword, date_prefix))
}

#[tauri::command]
fn backfill_unknown(st: State<'_, state::AppState>, ids: Vec<i64>, author: String) -> Result<usize, String> {
    state::backfill_unknown(&st, ids, author)
}

#[tauri::command]
fn preview_import(st: State<'_, state::AppState>, path: String, fallback_author: String) -> Result<ImportPreview, String> {
    Ok(state::preview_import(&st, path, fallback_author))
}

#[tauri::command]
fn commit_import(
    st: State<'_, state::AppState>, items: Vec<(String, String)>, allow_similar: bool,
) -> Result<WriteResult, String> {
    state::commit_import(&st, items, allow_similar)
}

#[tauri::command]
fn export_works(st: State<'_, state::AppState>, scope: String, path: String) -> Result<usize, String> {
    state::export_works(&st, scope, path)
}

#[tauri::command]
fn list_backups(st: State<'_, state::AppState>) -> Result<Vec<BackupInfo>, String> {
    Ok(state::list_backups_cmd(&st))
}

#[tauri::command]
fn create_backup(st: State<'_, state::AppState>, name: Option<String>) -> Result<String, String> {
    state::create_backup_cmd(&st, name)
}

#[tauri::command]
fn restore_backup(st: State<'_, state::AppState>, path: String) -> Result<usize, String> {
    state::restore_backup_cmd(&st, path)
}

#[tauri::command]
fn switch_db(st: State<'_, state::AppState>, path: String) -> Result<InitData, String> {
    state::switch_db(&st, path)
}

#[tauri::command]
fn set_config_author(st: State<'_, state::AppState>, author: String) -> Result<(), String> {
    state::set_config_author(&st, author)
}

#[tauri::command]
fn set_theme(st: State<'_, state::AppState>, theme: String) -> Result<(), String> {
    state::set_theme(&st, theme)
}

#[tauri::command]
fn get_history(st: State<'_, state::AppState>) -> Result<Vec<HistoryEntry>, String> {
    Ok(state::get_history(&st))
}

#[tauri::command]
fn log_frontend_error(st: State<'_, state::AppState>, message: String) -> Result<(), String> {
    state::log_frontend_error(&st, message);
    Ok(())
}

#[tauri::command]
fn apply_theme_caption(window: tauri::WebviewWindow, hex: String) -> Result<(), String> {
    state::set_window_caption(&window, &hex);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 高 DPI：Per-Monitor V2，WebView2 按系统缩放自适应
    #[cfg(windows)]
    {
        use windows::Win32::UI::HiDpi::{
            SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        };
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        // 部分受限桌面环境下 WebView2 渲染进程无法启动沙箱；
        // 默认追加 --no-sandbox，可用环境变量覆盖或 MCR_WEBVIEW_SANDBOX=1 恢复默认。
        if std::env::var("MCR_WEBVIEW_SANDBOX").is_err() {
            let cur = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").unwrap_or_default();
            if !cur.contains("--no-sandbox") {
                let next = if cur.trim().is_empty() {
                    "--no-sandbox".to_string()
                } else {
                    format!("{} --no-sandbox", cur)
                };
                std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", next);
            }
        }
    }

    std::panic::set_hook(Box::new(|info| {
        let msg = format!("未捕获异常：{}", info);
        let dir = config::script_dir();
        config::append_error_log(&dir, &msg);
        #[cfg(windows)]
        {
            use windows::core::HSTRING;
            use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
            let text = HSTRING::from(format!("程序发生异常，详情已写入错误日志：\n{}", dir.join("download_tool_错误日志.txt").display()));
            unsafe {
                let _ = MessageBoxW(None, &text, &HSTRING::from("作品代码登记 · 错误"), MB_OK | MB_ICONERROR);
            }
        }
    }));

    let st = match state::AppState::bootstrap() {
        Ok(s) => s,
        Err(e) => {
            config::append_error_log(&config::script_dir(), &format!("启动失败：{}", e));
            panic!("启动失败：{}", e);
        }
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(st)
        .setup(|app| {
            if let Some(w) = app.get_webview_window("main") {
                let st = app.state::<state::AppState>();
                let theme = st.inner.lock().config.theme.clone();
                state::set_window_caption(&w, config::theme_caption(&theme));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap, query_works, preview_input, write_input, next_anonymous,
            toggle_done, set_page_done, copy_codes, get_last_copy,
            update_work, replace_authors, get_work_authors, set_work_authors,
            rename_author, merge_authors, delete_works, undo_label, undo,
            unknown_works, backfill_unknown, preview_import, commit_import,
            export_works, list_backups, create_backup, restore_backup, switch_db,
            set_config_author, set_theme, get_history, log_frontend_error, apply_theme_caption,
        ])
        .run(tauri::generate_context!())
        .expect("应用启动失败");
}
