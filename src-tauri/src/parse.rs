use std::collections::HashSet;

pub const AUTHOR_SEP: &str = "、";
pub const UNKNOWN_AUTHOR: &str = "未标注";

pub fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{3400}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' |
        '\u{3000}'..='\u{303F}' | '\u{FF00}'..='\u{FFEF}')
}

/// 「像代码」= 不含中文、以字母或数字开头、仅含 [0-9A-Za-z\-_./ ]、且包含数字
pub fn looks_like_code(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() || is_cjk(s.chars().next().unwrap()) {
        return false;
    }
    let first = s.chars().next().unwrap();
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    let mut has_digit = false;
    for c in s.chars() {
        if c.is_ascii_digit() {
            has_digit = true;
        }
        if !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | ' ')) {
            return false;
        }
    }
    has_digit
}

pub fn normalize_code(raw: &str) -> (String, bool) {
    let t = raw.trim();
    let fixed = t.contains('_');
    (t.replace('_', "-"), fixed)
}

/// 作者框/作者列分隔：顿号、逗号、斜杠、加号（以及竖线、制表符）
pub fn split_authors(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for part in s.split(|c: char| matches!(c, '、' | ',' | '，' | '/' | '|' | '+' | '\t' | '\n')) {
        let p = part.trim();
        if !p.is_empty() && seen.insert(p.to_string()) {
            out.push(p.to_string());
        }
    }
    out
}

pub fn join_authors(authors: &[String]) -> String {
    authors.join(AUTHOR_SEP)
}

/// 把一段文本拆成代码 token；斜杠只有在作为分隔符且两侧均为代码时才拆
fn split_code_tokens(s: &str, ignored: &mut usize) -> Vec<String> {
    let mut out = Vec::new();
    for part in s.split(|c: char| c.is_whitespace() || matches!(c, ',' | '，' | '、' | ';' | '；' | '|')) {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if looks_like_code(p) {
            let (code, _) = normalize_code(p);
            out.push(code);
        } else if p.contains('/') {
            let pieces: Vec<&str> = p.split('/').map(str::trim).filter(|x| !x.is_empty()).collect();
            if !pieces.is_empty() && pieces.iter().all(|x| looks_like_code(x)) {
                for x in pieces {
                    let (code, _) = normalize_code(x);
                    out.push(code);
                }
            } else {
                *ignored += 1;
            }
        } else {
            *ignored += 1;
        }
    }
    out
}

/// 尝试把一行拆为「作者 + 代码」，返回作者显示串与规范化后的代码
fn parse_author_code_line(line: &str) -> Option<(String, String)> {
    let bytes = line.as_bytes();
    let mut sep_start = None;
    let mut sep_end = None;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\t' {
            sep_start = Some(i);
            sep_end = Some(i + 1);
            break;
        }
        if bytes[i] == b' ' {
            let mut j = i;
            while j < bytes.len() && bytes[j] == b' ' {
                j += 1;
            }
            sep_start = Some(i);
            sep_end = Some(j);
            break;
        }
        i += 1;
    }
    let (a, b) = (sep_start?, sep_end?);
    let left = line[..a].trim();
    let right = line[b..].trim();
    if left.is_empty() || right.is_empty() {
        return None;
    }
    let authors = split_authors(left);
    if authors.is_empty() || authors.iter().any(|a| looks_like_code(a)) {
        return None;
    }
    if !looks_like_code(right) {
        return None;
    }
    let (code, _) = normalize_code(right);
    Some((join_authors(&authors), code))
}

#[derive(Debug, Clone)]
pub struct ParsedBatch {
    pub mode: String,
    pub items: Vec<(String, String)>, // (author display, normalized code)
    pub underscore_fixed: usize,
    pub ignored_tokens: usize,
    pub default_anonymous: Option<String>,
    pub author_box_is_single_anonymous: bool,
    pub author_box: String,
}

pub fn parse_batch(text: &str, author_box: &str, next_anon: &str) -> ParsedBatch {
    let author_box = author_box.trim().to_string();
    let box_authors = split_authors(&author_box);
    let single_anon = if box_authors.len() == 1 {
        box_authors[0].strip_prefix("匿名").and_then(|n| n.parse::<u32>().ok()).map(|_| box_authors[0].clone())
    } else {
        None
    };

    let mut ignored = 0usize;
    let underscore_fixed = text.matches('_').count();
    let mut default_anonymous = None;

    let lines: Vec<String> = text.replace("\r\n", "\n").replace('\r', "\n")
        .split('\n').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();

    let mut mode = "pure".to_string();
    let mut raw_items: Vec<(String, String)> = Vec::new();

    if !lines.is_empty() {
        // 先逐行分析
        let ac: Vec<Option<(String, String)>> = lines.iter().map(|l| parse_author_code_line(l)).collect();
        let pure_tokens: Vec<Vec<String>> = lines.iter()
            .map(|l| split_code_tokens(l, &mut ignored)).collect();
        let ac_count = ac.iter().filter(|x| x.is_some()).count();

        // 规则 1：首行作者（首行不像代码且后续 ≥80% 行像代码）
        let first_line_author = lines.len() >= 2
            && !looks_like_code(&lines[0])
            && pure_tokens[0].is_empty()
            && ac[0].is_none()
            && {
                let rest = lines.len() - 1;
                let ok = pure_tokens.iter().skip(1).filter(|t| !t.is_empty()).count();
                ok * 5 >= rest * 4
            };

        // 规则 0：作者单独成行 + 代码单独成行（可重复/交替）
        // 例：甲\n4805301\n甲\n4805302 → 首行作者，重复作者行忽略
        // 例：甲\n4805301\n乙\n4805302 → 分段作者，各自作用于其后的代码行
        let code_only: Vec<bool> = lines.iter().enumerate().map(|(i, l)| {
            let mut ig = 0;
            let toks = split_code_tokens(l, &mut ig);
            ac[i].is_none() && ig == 0 && !toks.is_empty()
        }).collect();
        let author_only: Vec<bool> = lines.iter().enumerate().map(|(i, l)| {
            let mut ig = 0;
            let toks = split_code_tokens(l, &mut ig);
            ac[i].is_none() && toks.is_empty() && !looks_like_code(l) && !split_authors(l).is_empty()
        }).collect();
        let author_lines = author_only.iter().filter(|&&x| x).count();
        let code_lines = code_only.iter().filter(|&&x| x).count();
        let block_structure = lines.len() >= 4
            && author_only[0]
            && author_lines >= 2
            && code_lines >= 2
            && author_only.iter().zip(code_only.iter()).all(|(a, c)| *a || *c);

        if block_structure {
            let first = lines[0].as_str();
            let all_same = author_only.iter().enumerate()
                .filter(|(_, &flag)| flag)
                .all(|(i, _)| lines[i] == first);
            if all_same {
                mode = "first_line".to_string();
                let authors = join_authors(&split_authors(first));
                for (i, l) in lines.iter().enumerate() {
                    if code_only[i] {
                        let mut ig = 0;
                        for code in split_code_tokens(l, &mut ig) {
                            raw_items.push((authors.clone(), code.clone()));
                        }
                    }
                }
            } else {
                mode = "section".to_string();
                let mut active = String::new();
                for (i, l) in lines.iter().enumerate() {
                    if author_only[i] {
                        active = join_authors(&split_authors(l));
                    } else if code_only[i] {
                        let mut ig = 0;
                        for code in split_code_tokens(l, &mut ig) {
                            raw_items.push((active.clone(), code.clone()));
                        }
                    }
                }
            }
        } else if first_line_author {
            mode = "first_line".to_string();
            let authors = join_authors(&split_authors(&lines[0]));
            for tokens in pure_tokens.iter().skip(1) {
                for code in tokens {
                    raw_items.push((authors.clone(), code.clone()));
                }
            }
        } else if ac_count * 2 > lines.len() && ac.iter().enumerate().all(|(i, x)| x.is_some() || !pure_tokens[i].is_empty()) {
            // 规则 2：每行 作者+代码（多数行符合，其余为纯代码，用作者框兜底）
            mode = "per_line".to_string();
            let fallback = if box_authors.is_empty() {
                UNKNOWN_AUTHOR.to_string()
            } else {
                join_authors(&box_authors)
            };
            for i in 0..lines.len() {
                if let Some((a, code)) = &ac[i] {
                    raw_items.push((a.clone(), code.clone()));
                } else {
                    for code in &pure_tokens[i] {
                        raw_items.push((fallback.clone(), code.clone()));
                    }
                }
            }
        } else {
            // 规则 3：纯代码
            mode = "pure".to_string();
            for tokens in &pure_tokens {
                for code in tokens {
                    raw_items.push((String::new(), code.clone()));
                }
            }
            let authors = if !box_authors.is_empty() {
                join_authors(&box_authors)
            } else if raw_items.len() == 1 {
                UNKNOWN_AUTHOR.to_string()
            } else {
                default_anonymous = Some(next_anon.to_string());
                next_anon.to_string()
            };
            for item in &mut raw_items {
                item.0 = authors.clone();
            }
        }
    }

    // 下划线统计 + 同批去重（忽略大小写，保留首次写法与顺序）
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for (author, code) in raw_items {
        let (code, _) = normalize_code(&code);
        if seen.insert(code.to_lowercase()) {
            items.push((author, code));
        }
    }

    ParsedBatch {
        mode,
        items,
        underscore_fixed,
        ignored_tokens: ignored,
        default_anonymous,
        author_box_is_single_anonymous: single_anon.is_some(),
        author_box,
    }
}

/// Damerau-Levenshtein 距离 ≤ 1（替换、增删一位、相邻颠倒）
pub fn damerau_levenshtein_le_1(a: &str, b: &str) -> bool {
    if a == b {
        return false;
    }
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    if x.len().abs_diff(y.len()) > 1 {
        return false;
    }
    if x.len() == y.len() {
        let diff: Vec<usize> = (0..x.len()).filter(|&i| x[i] != y[i]).collect();
        if diff.len() == 1 {
            return true;
        }
        if diff.len() == 2 && diff[1] == diff[0] + 1
            && x[diff[0]] == y[diff[1]] && x[diff[1]] == y[diff[0]]
        {
            return true;
        }
        return false;
    }
    let (long, short) = if x.len() > y.len() { (&x, &y) } else { (&y, &x) };
    let mut i = 0;
    let mut skipped = false;
    let mut j = 0;
    while i < long.len() && j < short.len() {
        if long[i] == short[j] {
            i += 1;
            j += 1;
        } else if !skipped {
            skipped = true;
            i += 1;
        } else {
            return false;
        }
    }
    true
}

/// 等长纯数字或纯数字+连字符、数值差 1 的连续编号（不视为打错）
pub fn is_sequential_numeric_pair(a: &str, b: &str) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    if !a.chars().all(|c| c.is_ascii_digit() || c == '-')
        || !b.chars().all(|c| c.is_ascii_digit() || c == '-')
    {
        return false;
    }
    if a.chars().filter(|&c| c == '-').count() != b.chars().filter(|&c| c == '-').count() {
        return false;
    }
    if a.chars().zip(b.chars()).any(|(ca, cb)| (ca == '-') != (cb == '-')) {
        return false;
    }
    let da: String = a.chars().filter(|c| c.is_ascii_digit()).collect();
    let db: String = b.chars().filter(|c| c.is_ascii_digit()).collect();
    if da.is_empty() {
        return false;
    }
    match (da.parse::<u128>(), db.parse::<u128>()) {
        (Ok(na), Ok(nb)) => na.abs_diff(nb) == 1,
        _ => false,
    }
}

pub fn is_similar_code(a: &str, b: &str) -> bool {
    if a.chars().count() < 6 || b.chars().count() < 6 {
        return false;
    }
    if is_sequential_numeric_pair(a, b) {
        return false;
    }
    damerau_levenshtein_le_1(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_pure_comma_space() {
        let b = parse_batch("111, 222 333\n444、555", "", "匿名1");
        assert_eq!(b.mode, "pure");
        assert_eq!(b.items.len(), 5);
        assert_eq!(b.default_anonymous.as_deref(), Some("匿名1"));
        assert!(b.items.iter().all(|(a, _)| a == "匿名1"));
    }

    #[test]
    fn parse_single_unknown() {
        let b = parse_batch("4805309", "", "匿名7");
        assert_eq!(b.mode, "pure");
        assert_eq!(b.items, vec![("未标注".to_string(), "4805309".to_string())]);
        assert_eq!(b.default_anonymous, None);
    }

    #[test]
    fn parse_first_line_author() {
        let b = parse_batch("夏乃向日葵、乙叶酱\n4805309\n4805310", "", "匿名1");
        assert_eq!(b.mode, "first_line");
        assert_eq!(b.items.len(), 2);
        assert_eq!(b.items[0].0, "夏乃向日葵、乙叶酱");
    }

    #[test]
    fn parse_repeated_author_lines() {
        let b = parse_batch("甲\n4805301\n甲\n4805302", "", "匿名9");
        assert_eq!(b.mode, "first_line");
        assert_eq!(b.items, vec![("甲".into(), "4805301".into()), ("甲".into(), "4805302".into())]);
        assert_eq!(b.default_anonymous, None);

        let c = parse_batch("甲\n4805301\n4805302\n甲\n4805303", "作者框", "匿名9");
        assert_eq!(c.mode, "first_line");
        assert_eq!(c.items.len(), 3);
        assert!(c.items.iter().all(|(a, _)| a == "甲"));

        let d = parse_batch("甲\n4805301\n乙\n4805302", "", "匿名9");
        assert_eq!(d.mode, "section");
        assert_eq!(d.items, vec![("甲".into(), "4805301".into()), ("乙".into(), "4805302".into())]);
        assert_eq!(d.default_anonymous, None);
    }

    #[test]
    fn parse_per_line_with_fallback() {
        let b = parse_batch("甲\tA_B1\n乙  4805309\n4805311", "兜底", "匿名1");
        assert_eq!(b.mode, "per_line");
        assert_eq!(b.items.len(), 3);
        assert_eq!(b.items[0], ("甲".into(), "A-B1".into()));
        assert_eq!(b.items[1], ("乙".into(), "4805309".into()));
        assert_eq!(b.items[2], ("兜底".into(), "4805311".into()));
        assert_eq!(b.underscore_fixed, 1);
    }

    #[test]
    fn similar_rules() {
        assert!(!is_similar_code("4805309", "4805308")); // 连续编号，不误报
        assert!(!is_similar_code("042517-419", "042517-420"));
        assert!(is_similar_code("STARS-016", "STARS-0166")); // 增删一位
        assert!(is_similar_code("STARS-016", "STARS-015")); // 含字母，数值差 1 仍提醒
        assert!(is_similar_code("4805309", "4805390")); // 相邻颠倒
        assert!(!is_similar_code("A1", "A2")); // 长度 < 6
    }
}
