#![cfg(test)]

use std::path::PathBuf;

use crate::config::Config;
use crate::db::Db;
use crate::state::{self, AppState};
use crate::types::{Filter, WorkRow};

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "mcr_test_{}_{}_{}", tag, std::process::id(),
        chrono::Local::now().format("%H%M%S%3f")
    ));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn filter(scope: &str) -> Filter {
    Filter { keyword: String::new(), author: String::new(), scope: scope.into(),
        sort_col: "created".into(), sort_dir: "desc".into() }
}

#[test]
fn t01_single_pure_unknown_no_pollution() {
    let dir = temp_dir("t01");
    let st = AppState::for_dir(&dir).unwrap();
    let r = state::write_input(&st, "4805309".into(), "".into(), false).unwrap();
    assert_eq!(r.written, 1);
    assert_eq!(r.author_display, "未标注");
    assert_eq!(r.status_text.contains("Ctrl+Z"), true);
    let q = state::query_works(&st, filter("全部"));
    assert_eq!(q.rows[0].code, "4805309");
    assert_eq!(q.rows[0].author, "未标注");
    assert_eq!(st.inner.lock().config.author, "");
}

#[test]
fn t02_multi_pure_auto_anonymous_and_increment() {
    let dir = temp_dir("t02");
    let st = AppState::for_dir(&dir).unwrap();
    let p = state::preview_input(&st, "111\n222\n333".into(), "".into());
    assert_eq!(p.mode, "pure");
    assert_eq!(p.default_anonymous.as_deref(), Some("匿名1"));
    assert_eq!(p.writable, 3);
    let r1 = state::write_input(&st, "111\n222\n333".into(), "".into(), false).unwrap();
    assert_eq!(r1.written, 3);
    assert_eq!(r1.author_display, "匿名1");
    assert_eq!(r1.new_author_box, None);
    assert_eq!(st.inner.lock().config.author, "");
    let p2 = state::preview_input(&st, "444\n555".into(), "".into());
    assert_eq!(p2.default_anonymous.as_deref(), Some("匿名2"));
    let r2 = state::write_input(&st, "444\n555".into(), "".into(), false).unwrap();
    assert_eq!(r2.author_display, "匿名2");
    assert_eq!(state::query_works(&st, filter("全部")).stats.total, 5);
}

#[test]
fn t02b_repeated_author_line_not_anonymous() {
    let dir = temp_dir("t02b");
    let st = AppState::for_dir(&dir).unwrap();
    let text = "甲\n4805301\n甲\n4805302";
    let p = state::preview_input(&st, text.into(), "".into());
    assert_eq!(p.mode, "first_line");
    assert_eq!(p.default_anonymous, None);
    assert_eq!(p.items.len(), 2);
    assert!(p.items.iter().all(|i| i.author == "甲"));
    let r = state::write_input(&st, text.into(), "".into(), false).unwrap();
    assert_eq!(r.written, 2);
    assert_eq!(r.author_display, "甲");
    assert_eq!(r.new_author_box, None);
    assert_eq!(st.inner.lock().config.author, "");
    let q = state::query_works(&st, filter("全部"));
    assert_eq!(q.rows.len(), 2);
    assert!(q.rows.iter().all(|x| x.author == "甲" && state::get_work_authors(&st, x.id) == vec!["甲".to_string()]));
}

#[test]
fn t03_manual_anonymous_auto_advance() {
    let dir = temp_dir("t03");
    let st = AppState::for_dir(&dir).unwrap();
    let r = state::write_input(&st, "777\n888".into(), "匿名5".into(), false).unwrap();
    assert_eq!(r.written, 2);
    assert_eq!(r.new_author_box.as_deref(), Some("匿名6"));
    assert_eq!(st.inner.lock().config.author, "匿名6");
    // 合作作品/首行格式不会触发换号
    let r2 = state::write_input(&st, "甲\t999\n乙 1000".into(), "匿名6".into(), false).unwrap();
    assert_eq!(r2.new_author_box, None);
    assert_eq!(st.inner.lock().config.author, "匿名6");
    // 删除匿名5全部记录后编号仍不回头
    let ids = state::query_works(&st, filter("全部")).rows.iter()
        .filter(|r| r.author == "匿名5").map(|r| r.id).collect();
    state::delete_works(&st, ids).unwrap();
    assert_eq!(state::next_anonymous(&st), "匿名6");
    // 手动 匿名6 纯代码写入 → 换到 匿名7；再删除 匿名6 全部记录，仍不复用 6
    let r3 = state::write_input(&st, "1001".into(), "匿名6".into(), false).unwrap();
    assert_eq!(r3.new_author_box.as_deref(), Some("匿名7"));
    state::delete_works(&st, r3.ids).unwrap();
    assert_eq!(state::next_anonymous(&st), "匿名7");
}

#[test]
fn t04_three_parse_formats() {
    let dir = temp_dir("t04");
    let st = AppState::for_dir(&dir).unwrap();
    let a = state::preview_input(&st, "111, 222 333\n444、555".into(), "甲".into());
    assert_eq!(a.mode, "pure");
    assert_eq!(a.items.len(), 5);
    assert!(a.items.iter().all(|i| i.author == "甲"));
    let b = state::preview_input(&st, "夏乃向日葵、乙叶酱\nSTARS-016\nSTARS-017".into(), "忽略我".into());
    assert_eq!(b.mode, "first_line");
    assert_eq!(b.items[0].author, "夏乃向日葵、乙叶酱");
    let c = state::preview_input(&st, "作者甲\tA_B1\n作者乙  4805309\n4805311".into(), "兜底".into());
    assert_eq!(c.mode, "per_line");
    assert_eq!(c.items[0], crate::types::ParsedItem {
        author: "作者甲".into(), code: "A-B1".into(), status: "new".into(),
        exists_author: None, exists_done: None, similar_to: None,
    });
    assert_eq!(c.items[2].author, "兜底");
    assert_eq!(c.underscore_fixed, 1);
    assert_eq!(st.inner.lock().config.author, "");
}

#[test]
fn t05_normalize_dedupe_casefold_and_existing_author() {
    let dir = temp_dir("t05");
    let st = AppState::for_dir(&dir).unwrap();
    state::write_input(&st, "STARS_016".into(), "作者甲".into(), false).unwrap();
    let ids = state::query_works(&st, filter("全部")).rows.iter().map(|r| r.id).collect();
    state::toggle_done(&st, ids, true).unwrap();
    let p = state::preview_input(&st, "stars-016\nSTARS-016\nstars_016\nNEW-001".into(), "乙".into());
    assert_eq!(p.items.len(), 2); // 同批忽略大小写去重
    assert_eq!(p.existing, 1);
    assert_eq!(p.writable, 1);
    assert_eq!(p.items[0].exists_author.as_deref(), Some("作者甲·已下载"));
    let r = state::write_input(&st, "stars-016\nSTARS-016\nNEW-001".into(), "乙".into(), false).unwrap();
    assert_eq!(r.written, 1);
    assert_eq!(r.skipped, 1);
    assert_eq!(r.skipped_details[0].contains("作者甲·已下载"), true);
    assert_eq!(state::query_works(&st, filter("全部")).stats.total, 2);
}

#[test]
fn t06_similar_confirm_and_sequential_exclusion() {
    let dir = temp_dir("t06");
    let st = AppState::for_dir(&dir).unwrap();
    state::write_input(&st, "4805310".into(), "甲".into(), false).unwrap();
    // 连续数字编号不提醒
    let p1 = state::preview_input(&st, "4805309".into(), "甲".into());
    assert_eq!(p1.similar.len(), 0);
    let r1 = state::write_input(&st, "4805309".into(), "甲".into(), false).unwrap();
    assert_eq!(r1.written, 1);
    // 含字母的差 1 位要提醒
    state::write_input(&st, "STARS-016".into(), "甲".into(), false).unwrap();
    let p2 = state::preview_input(&st, "STARS-015".into(), "甲".into());
    assert_eq!(p2.similar.len(), 1);
    let r2 = state::write_input(&st, "STARS-015".into(), "甲".into(), false).unwrap();
    assert_eq!(r2.needs_similar_confirm, true);
    assert_eq!(r2.written, 0);
    let r3 = state::write_input(&st, "STARS-015".into(), "甲".into(), true).unwrap();
    assert_eq!(r3.written, 1);
}

#[test]
fn t07_sorting_and_locate_ids() {
    let dir = temp_dir("t07");
    let st = AppState::for_dir(&dir).unwrap();
    {
        let inner = st.inner.lock();
        inner.db.insert_work("100", &["乙".into()], false, "2026-12-20 10:00:00", None, None).unwrap();
        inner.db.insert_work("20", &["甲".into()], false, "2026-12-21 10:00:00", None, None).unwrap();
        inner.db.insert_work("3", &["甲、乙".into()], false, "2026-12-21 10:00:00", None, None).unwrap();
    }
    let mut f = filter("全部");
    let desc = state::query_works(&st, f.clone());
    assert_eq!(desc.rows.iter().map(|r| r.code.as_str()).collect::<Vec<_>>(), vec!["3", "20", "100"]);
    f.sort_dir = "asc".into();
    let asc = state::query_works(&st, f.clone());
    assert_eq!(asc.rows.iter().map(|r| r.code.as_str()).collect::<Vec<_>>(), vec!["100", "20", "3"]);
    f.sort_col = "code".into(); f.sort_dir = "asc".into();
    let by_code = state::query_works(&st, f.clone());
    assert_eq!(by_code.rows.iter().map(|r| r.code.as_str()).collect::<Vec<_>>(), vec!["3", "20", "100"]);
    f.sort_col = "author".into();
    let by_author = state::query_works(&st, f);
    assert_eq!(by_author.rows.iter().map(|r| r.author.as_str()).collect::<Vec<_>>(),
        vec!["乙", "甲", "甲、乙"]);
    // 写入返回新 id 供前端按当前排序定位
    let w = state::write_input(&st, "777".into(), "甲".into(), false).unwrap();
    assert_eq!(w.ids.len(), 1);
    let q = state::query_works(&st, filter("待下载"));
    assert!(q.rows.iter().any(|r| r.id == w.ids[0]));
}

#[test]
fn t08_done_copy_and_filters() {
    let dir = temp_dir("t08");
    let st = AppState::for_dir(&dir).unwrap();
    state::write_input(&st, "4805309\n4805310".into(), "甲".into(), false).unwrap();
    let all = state::query_works(&st, filter("全部")).rows;
    assert_eq!(all.len(), 2);
    state::toggle_done(&st, vec![all[0].id], true).unwrap();
    assert_eq!(state::query_works(&st, filter("待下载")).rows.len(), 1);
    assert_eq!(state::query_works(&st, filter("已下载")).rows.len(), 1);
    // 已下载仍拦查重
    let p = state::preview_input(&st, all[0].code.clone(), "乙".into());
    assert_eq!(p.existing, 1);
    assert_eq!(p.items[0].exists_author.as_deref(), Some("甲·已下载"));
    // 复制（带作者名、逗号分隔、即标记）
    let cp = state::copy_codes(&st, Some(vec![all[1].id]), None, "逗号".into(), true, true).unwrap();
    assert_eq!(cp.text, format!("甲 {}", all[1].code));
    assert_eq!(cp.marked, 1);
    let last = state::get_last_copy(&st).unwrap();
    assert_eq!(last.count, 1);
    assert_eq!(last.items[0].code, all[1].code);
    // 此时两条均已下载；范围批量恢复
    assert_eq!(state::query_works(&st, filter("已下载")).rows.len(), 2);
    let n = state::set_page_done(&st, filter("已下载"), false).unwrap();
    assert_eq!(n, 2);
    assert_eq!(state::query_works(&st, filter("待下载")).rows.len(), 2);
}

#[test]
fn t09_edit_authors_collaborators_rename_merge() {
    let dir = temp_dir("t09");
    let st = AppState::for_dir(&dir).unwrap();
    state::write_input(&st, "111\n222\n333".into(), "甲、乙".into(), false).unwrap();
    let rows = state::query_works(&st, filter("全部")).rows;
    let id = rows[0].id;
    // 修改代码冲突拦截
    assert!(state::update_work(&st, id, "222".into(), "甲、乙".into()).is_err());
    let updated = state::update_work(&st, id, "999".into(), "甲、乙、丙".into()).unwrap();
    assert_eq!(updated.code, "999");
    assert_eq!(state::get_work_authors(&st, id).len(), 3);
    // F2 整体替换
    state::replace_authors(&st, vec![rows[1].id], "丁、戊".into()).unwrap();
    assert_eq!(state::get_work_authors(&st, rows[1].id), vec!["丁", "戊"]);
    // F3 合作者增删
    state::set_work_authors(&st, id, vec!["甲".into(), "乙".into()]).unwrap();
    assert_eq!(state::query_works(&st, filter("全部")).rows.iter().find(|r| r.id == id).unwrap().author, "甲、乙");
    // 改名只替换合作作品中对应那位
    state::rename_author(&st, "乙".into(), "乙真名".into()).unwrap();
    let r = state::query_works(&st, filter("全部")).rows.iter().find(|x| x.id == id).unwrap().clone();
    assert_eq!(r.author, "甲、乙真名");
    assert_eq!(state::get_work_authors(&st, id), vec!["乙真名", "甲"]);
    // 关键字模糊匹配显示串（两条合作作品含「乙真名」）
    let q = state::query_works(&st, Filter { keyword: "乙真名".into(), ..filter("全部") });
    assert_eq!(q.filter_subtotal, 2);
    // 合并去重
    state::merge_authors(&st, vec!["甲".into(), "乙真名".into()], "甲".into()).unwrap();
    let r = state::query_works(&st, filter("全部")).rows.iter().find(|x| x.id == id).unwrap().clone();
    assert_eq!(r.author, "甲");
    assert_eq!(state::get_work_authors(&st, id), vec!["甲"]);
    assert_eq!(state::query_works(&st, Filter { keyword: "乙真名".into(), ..filter("全部") }).filter_subtotal, 0);
    assert_eq!(state::query_works(&st, filter("全部")).stats.authors, 3);
}

#[test]
fn t10_delete_backups_and_unified_undo() {
    let dir = temp_dir("t10");
    let st = AppState::for_dir(&dir).unwrap();
    let _w = state::write_input(&st, "AAA-001\nAAA-002".into(), "甲".into(), false).unwrap();
    // 撤销写入
    state::undo(&st).unwrap();
    assert_eq!(state::query_works(&st, filter("全部")).stats.total, 0);
    assert!(state::undo_label(&st).is_none());
    // 删除 + 备份 + 撤销删除
    let w = state::write_input(&st, "BBB-001\nBBB-002".into(), "甲".into(), false).unwrap();
    let backups = state::list_backups_cmd(&st);
    assert!(backups.iter().any(|b| b.name.contains("撤销写入前备份")));
    state::delete_works(&st, w.ids.clone()).unwrap();
    assert_eq!(state::query_works(&st, filter("全部")).stats.total, 0);
    assert!(state::list_backups_cmd(&st).iter().any(|b| b.name.contains("删除前备份")));
    let u = state::undo(&st).unwrap();
    assert_eq!(u.count, 2);
    let rows = state::query_works(&st, filter("全部")).rows;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.iter().find(|r| r.code == "BBB-001").unwrap().author, "甲");
    // 撤销回填
    let id = rows[0].id;
    st.inner.lock().db.set_work_authors(id, &["未标注".into()]).unwrap();
    state::backfill_unknown(&st, vec![id], "回填者".into()).unwrap();
    assert_eq!(st.inner.lock().db.get_row(id).unwrap().author, "回填者");
    state::undo(&st).unwrap();
    assert_eq!(st.inner.lock().db.get_row(id).unwrap().author, "未标注");
}

#[test]
fn t11_backfill_import_export_roundtrip() {
    let dir = temp_dir("t11");
    let st = AppState::for_dir(&dir).unwrap();
    let w = state::write_input(&st, "4805309\n4805310".into(), "".into(), false).unwrap();
    let id = w.ids[0];
    {
        let inner = st.inner.lock();
        for &x in &w.ids {
            inner.db.set_work_authors(x, &["未标注".into()]).unwrap();
        }
    }
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let unknown = state::unknown_works(&st, "48053".into(), today.clone());
    assert_eq!(unknown.len(), 2);
    assert_eq!(state::unknown_works(&st, "4805309".into(), "1999-01-01".into()).len(), 0);
    let n = state::backfill_unknown(&st, vec![id], "甲、乙".into()).unwrap();
    assert_eq!(n, 1);
    assert_eq!(state::query_works(&st, filter("全部")).rows.iter().find(|r| r.id == id).unwrap().author, "甲、乙");
    assert_eq!(state::get_work_authors(&st, id), vec!["乙", "甲"]);
    // 导出待下载 → 再导入（闭环）
    let out = dir.join("export.txt");
    state::export_works(&st, "pending".into(), out.to_string_lossy().to_string()).unwrap();
    let p = state::preview_import(&st, out.to_string_lossy().to_string(), "".into());
    assert_eq!(p.encoding, "UTF-8");
    assert_eq!(p.existing, 2);
    assert_eq!(p.writable, 0);
    // GBK 清单导入
    let gbk_path = dir.join("gbk.txt");
    let (bytes, _, _) = encoding_rs::GBK.encode("丙\t1234567\n\t1234568\n");
    std::fs::write(&gbk_path, &bytes).unwrap();
    let pg = state::preview_import(&st, gbk_path.to_string_lossy().to_string(), "兜底".into());
    assert_eq!(pg.encoding, "GBK");
    assert_eq!(pg.writable, 2);
    let items = pg.items.iter().map(|i| (i.author.clone(), i.code.clone())).collect();
    let ir = state::commit_import(&st, items, false).unwrap();
    assert_eq!(ir.written, 2);
    let rows = state::query_works(&st, filter("全部")).rows;
    assert!(rows.iter().any(|r| r.code == "1234567" && r.author == "丙"));
    assert!(rows.iter().any(|r| r.code == "1234568" && r.author == "兜底"));
}

#[test]
fn t12_backup_restore_config_fallback_theme() {
    let dir = temp_dir("t12");
    let st = AppState::for_dir(&dir).unwrap();
    state::write_input(&st, "1002003".into(), "甲".into(), false).unwrap();
    let b = state::create_backup_cmd(&st, None).unwrap();
    state::delete_works(&st, state::query_works(&st, filter("全部")).rows.iter().map(|r| r.id).collect()).unwrap();
    assert_eq!(state::query_works(&st, filter("全部")).stats.total, 0);
    let n = state::restore_backup_cmd(&st, b).unwrap();
    assert_eq!(n, 1);
    assert_eq!(state::query_works(&st, filter("全部")).stats.total, 1);
    assert!(state::list_backups_cmd(&st).iter().any(|x| x.name.contains("恢复前备份")));
    assert!(state::undo_label(&st).is_none());
    state::set_theme(&st, "gruvbox-dark".into()).unwrap();
    assert_eq!(st.inner.lock().config.theme, "gruvbox-dark");
    // 配置路径失效静默回退
    let cfg_path = dir.join("config.txt");
    std::fs::write(&cfg_path, "D:\\nonexistent_dir_xyz\\missing.db\n甲\nnord-light\n").unwrap();
    let cfg = Config::load(&dir);
    assert_eq!(cfg.db_path, dir.join("works.db"));
    assert_eq!(cfg.author, "甲");
}

#[test]
fn t13_legacy_db_migration_and_case_conflicts() {
    let dir = temp_dir("t13");
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("works.db");
    {
        let c = rusqlite::Connection::open(&db_path).unwrap();
        c.execute_batch("PRAGMA journal_mode=DELETE;
            CREATE TABLE works (id INTEGER PRIMARY KEY AUTOINCREMENT, code TEXT NOT NULL UNIQUE,
              author TEXT NOT NULL DEFAULT '未标注', done INTEGER NOT NULL DEFAULT 0,
              created_at TEXT NOT NULL DEFAULT '', done_at TEXT);
            INSERT INTO works (id, code, author, created_at) VALUES
              (1, 'STARS-016', '甲、乙', '2026-01-01 10:00:00'),
              (2, 'stars-016', '丙', '2026-01-01 10:00:00');
            CREATE TABLE work_authors (work_id INTEGER NOT NULL, author TEXT NOT NULL, PRIMARY KEY (work_id, author));
            INSERT INTO work_authors VALUES (1, '甲'); -- 只留甲，乙已移除
        ").unwrap();
    }
    let db = Db::open(&db_path).unwrap();
    let authors = db.get_authors_of(1);
    assert_eq!(authors, vec!["甲"]); // 不得把已移除的乙重新加回来
    assert_eq!(db.get_authors_of(2), vec!["丙"]); // 只补缺失的
    assert_eq!(db.stats().total, 2); // 历史大小写冲突保留不崩溃
    assert!(db.next_anonymous().starts_with("匿名"));
}

#[test]
fn t14_copy_mark_order_clipboard() {
    let dir = temp_dir("t14");
    let st = AppState::for_dir(&dir).unwrap();
    state::write_input(&st, "9001001\n9001002".into(), "甲".into(), false).unwrap();
    let ids = state::query_works(&st, filter("全部")).rows.iter().map(|r| r.id).collect::<Vec<_>>();
    let cp = state::copy_codes(&st, Some(ids.clone()), None, "换行".into(), false, true).unwrap();
    assert!(cp.clipboard_ok);
    assert_eq!(cp.text, "9001002\n9001001");
    assert_eq!(state::query_works(&st, filter("待下载")).rows.len(), 0);
    assert_eq!(state::query_works(&st, filter("已下载")).rows.len(), 2);
    let _: Vec<WorkRow> = state::query_works(&st, filter("全部")).rows;
}

#[test]
fn t15_code_sort_desc_numeric_first() {
    let dir = temp_dir("t15");
    let st = AppState::for_dir(&dir).unwrap();
    state::write_input(&st, "3\n100\n20\nSTARS-016\nABP-918".into(), "甲".into(), false).unwrap();
    let mut f = Filter { sort_col: "code".into(), sort_dir: "asc".into(), ..filter("全部") };
    let asc = state::query_works(&st, f.clone());
    assert_eq!(asc.rows.iter().map(|r| r.code.as_str()).collect::<Vec<_>>(),
        vec!["3", "20", "100", "ABP-918", "STARS-016"]);
    f.sort_dir = "desc".into();
    let desc = state::query_works(&st, f);
    assert_eq!(desc.rows.iter().map(|r| r.code.as_str()).collect::<Vec<_>>(),
        vec!["100", "20", "3", "STARS-016", "ABP-918"]);
}

#[test]
fn t16_real_db_copy_compatibility() {
    let Ok(real) = std::env::var("MCR_REAL_DB") else { return; };
    if !std::path::Path::new(&real).is_file() { return; }
    let dir = temp_dir("t16");
    let copy = dir.join("works.db");
    std::fs::copy(&real, &copy).unwrap();
    let st = AppState::for_dir(&dir).unwrap();
    let q = state::query_works(&st, filter("全部"));
    assert!(q.stats.total >= 1300);
    assert_eq!(q.stats.total, q.stats.pending + q.stats.done);
    assert_eq!(q.authors.iter().map(|a| a.count).sum::<i64>(),
        rusqlite::Connection::open(&copy).unwrap()
            .query_row("SELECT count(*) FROM work_authors", [], |r| r.get::<_, i64>(0)).unwrap());
    // 查重预览在真实库上不崩溃
    let p = state::preview_input(&st, "4805309\nSTARS-016\n4805310".into(), "".into());
    assert!(p.existing >= 1);
}
