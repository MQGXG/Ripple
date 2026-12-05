use std::path::Path;

use crate::error::AppError;

pub const MAX_TXT_BYTES: u64 = 50 * 1024 * 1024;
const MAX_CHAPTERS: usize = 5_000;
const METADATA_SCAN_LINES: usize = 40;

#[derive(Debug, Clone)]
pub struct ParsedText {
    pub title: String,
    pub authors: Vec<String>,
    pub description: Option<String>,
    pub text: String,
    pub chapters: Vec<ParsedTextChapter>,
}

#[derive(Debug, Clone)]
pub struct ParsedTextChapter {
    pub title: String,
    pub line_index: usize,
}

/// 解析 TXT / Markdown：统一转换为 UTF-8，提取书名/作者/简介，
/// 并按常见章节标题切分目录。只读取文本，不执行任何内容。
pub fn parse_text(path: &Path) -> Result<ParsedText, AppError> {
    let metadata = std::fs::metadata(path)?;

    if metadata.len() > MAX_TXT_BYTES {
        return Err(parse_error(format!(
            "文本文件超过 {} MB 的导入上限",
            MAX_TXT_BYTES / 1024 / 1024
        )));
    }

    let bytes = std::fs::read(path)?;
    let text = normalize_newlines(&decode_text(&bytes));

    let lines: Vec<&str> = text.lines().collect();
    let head: Vec<&str> = lines.iter().take(METADATA_SCAN_LINES).copied().collect();

    let title = extract_metadata(&head, &["书名", "标题", "title"])
        .or_else(|| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "未命名文本".to_string());

    let authors = extract_metadata(&head, &["作者", "author"])
        .map(|value| split_authors(&value))
        .unwrap_or_default();

    let description = extract_metadata(&head, &["简介", "内容简介", "description"])
        .map(|value| truncate_chars(strip_tags(&value), 20_000))
        .filter(|value| !value.is_empty());

    let mut chapters = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        if is_heading(line) {
            chapters.push(ParsedTextChapter {
                title: truncate_chars(line.trim().to_string(), 200),
                line_index: index,
            });
        }
    }

    if chapters.is_empty() {
        chapters.push(ParsedTextChapter {
            title: "全文".to_string(),
            line_index: 0,
        });
    }

    chapters.truncate(MAX_CHAPTERS);

    Ok(ParsedText {
        title: truncate_chars(clean_text(&title), 500),
        authors,
        description,
        text,
        chapters,
    })
}

fn decode_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }

    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|chunk| u16::from_le_bytes(*chunk))
            .collect();
        return String::from_utf16_lossy(&units);
    }

    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|chunk| u16::from_be_bytes(*chunk))
            .collect();
        return String::from_utf16_lossy(&units);
    }

    match std::str::from_utf8(bytes) {
        Ok(value) => value.to_string(),
        Err(_) => encoding_rs::GB18030.decode(bytes).0.into_owned(),
    }
}

fn normalize_newlines(value: &str) -> String {
    value.replace("\r\n", "\n").replace('\r', "\n")
}

fn extract_metadata(lines: &[&str], keys: &[&str]) -> Option<String> {
    for line in lines {
        let Some((key, value)) = line.split_once([':', '：']) else {
            continue;
        };

        let key = key.trim().to_ascii_lowercase();

        if keys.iter().any(|expected| key == *expected) {
            let value = value.trim();

            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }

    None
}

fn split_authors(value: &str) -> Vec<String> {
    let mut authors = Vec::new();

    for part in value.split(['、', ',', '，', '/', '&']) {
        let name = clean_text(part);

        if !name.is_empty() && !authors.iter().any(|existing| existing == &name) {
            authors.push(truncate_chars(name, 200));
        }
    }

    authors
}

/// 识别常见章节标题：`第1章`、`第十二卷`、`Chapter 3`，并限制行长度，
/// 避免把正文里的普通句子误判为标题。
pub fn is_heading(line: &str) -> bool {
    let trimmed = line.trim();

    if trimmed.is_empty() || trimmed.chars().count() > 80 {
        return false;
    }

    if let Some(rest) = trimmed.strip_prefix('第') {
        let mut index = 0;
        let mut digits = 0;

        for character in rest.chars() {
            if character.is_ascii_digit() || "零一二三四五六七八九十百千万两".contains(character)
            {
                digits += 1;
                index += 1;
            } else {
                break;
            }
        }

        if digits > 0 {
            if let Some(next) = rest.chars().nth(index) {
                if "章节卷回部篇".contains(next) {
                    return true;
                }
            }
        }
    }

    let lower = trimmed.to_ascii_lowercase();

    if let Some(rest) = lower.strip_prefix("chapter") {
        let rest = rest.trim_start();

        if let Some(first) = rest.chars().next() {
            if first.is_ascii_digit() {
                return true;
            }
        }
    }

    false
}

fn clean_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_tags(value: &str) -> String {
    let mut output = String::new();
    let mut in_tag = false;

    for character in value.chars() {
        match character {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => output.push(character),
            _ => {}
        }
    }

    output
}

fn truncate_chars(value: String, max: usize) -> String {
    if value.chars().count() > max {
        value.chars().take(max).collect()
    } else {
        value
    }
}

fn parse_error(message: impl Into<String>) -> AppError {
    AppError::business("BOOK_PARSE_FAILED", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use uuid::Uuid;

    fn temp_text(contents: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("ripple-txt-{}.txt", Uuid::new_v4()));
        std::fs::write(&path, contents).expect("write");
        path
    }

    #[test]
    fn extracts_metadata_and_chapters() {
        let path = temp_text(
            "书名：龙族\n作者：江南\n简介：一本测试书\n\n第1章 开始\n正文一\n\n第2章 继续\n正文二\n",
        );

        let parsed = parse_text(&path).expect("parse");
        assert_eq!(parsed.title, "龙族");
        assert_eq!(parsed.authors, vec!["江南".to_string()]);
        assert_eq!(parsed.description.as_deref(), Some("一本测试书"));
        assert_eq!(parsed.chapters.len(), 2);
        assert_eq!(parsed.chapters[0].title, "第1章 开始");
        assert_eq!(parsed.chapters[1].title, "第2章 继续");

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn falls_back_to_single_chapter_without_headings() {
        let path = temp_text("只有正文，没有章节标题。\n第二行。\n");
        let parsed = parse_text(&path).expect("parse");

        assert_eq!(parsed.chapters.len(), 1);
        assert_eq!(parsed.chapters[0].title, "全文");
        assert_eq!(parsed.chapters[0].line_index, 0);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn decodes_gb18030_fallback() {
        let path = std::env::temp_dir().join(format!("ripple-gbk-{}.txt", Uuid::new_v4()));
        let (encoded, _, _) =
            encoding_rs::GB18030.encode("书名：测试书\n作者：张三\n第1章 开始\n正文\n");
        std::fs::write(&path, encoded.as_ref()).expect("write");

        let parsed = parse_text(&path).expect("parse");
        assert_eq!(parsed.title, "测试书");
        assert_eq!(parsed.authors, vec!["张三".to_string()]);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn detects_heading_shapes_without_false_positives() {
        assert!(is_heading("第1章 献词"));
        assert!(is_heading("第十二卷 风起"));
        assert!(is_heading("Chapter 3"));
        assert!(!is_heading("他说：第一章写得不错。"));
        assert!(!is_heading("这是一个普通句子。"));
        assert!(!is_heading(""));
    }
}
