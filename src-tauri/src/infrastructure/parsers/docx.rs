use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::{BytesStart, BytesText, Event};
use quick_xml::Reader;
use zip::result::ZipError;
use zip::ZipArchive;

use crate::error::AppError;
use crate::infrastructure::parsers::txt::is_heading;

const MAX_DOCX_BYTES: u64 = 50 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 10_000;
const MAX_TOTAL_UNCOMPRESSED: u64 = 1024 * 1024 * 1024;
const MAX_XML_BYTES: u64 = 64 * 1024 * 1024;
const MAX_CHAPTERS: usize = 5_000;

#[derive(Debug, Clone)]
pub struct ParsedDocx {
    pub title: String,
    pub authors: Vec<String>,
    pub chapters: Vec<ParsedDocxChapter>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ParsedDocxChapter {
    pub title: String,
    pub markdown: String,
}

#[derive(Default)]
struct DocxParagraph {
    style: Option<String>,
    runs: Vec<DocxRun>,
    text: String,
    is_list: bool,
}

#[derive(Default)]
struct DocxRun {
    text: String,
    bold: bool,
    italic: bool,
    strike: bool,
}

/// 解析 DOCX 正文为章节 Markdown。
/// 只读取 word/document.xml 与 docProps/core.xml，不执行宏或外部关系。
pub fn parse_docx(path: &Path) -> Result<ParsedDocx, AppError> {
    let metadata = std::fs::metadata(path)?;

    if metadata.len() > MAX_DOCX_BYTES {
        return Err(parse_error(format!(
            "DOCX 文件超过 {} MB 的导入上限",
            MAX_DOCX_BYTES / 1024 / 1024
        )));
    }

    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file).map_err(zip_error)?;
    ensure_limits(&mut archive)?;

    let document = read_entry(&mut archive, "word/document.xml")?;
    let core = read_entry(&mut archive, "docProps/core.xml").ok();
    let (core_title, core_authors) = core
        .as_deref()
        .map(parse_core_properties)
        .unwrap_or_default();

    let (paragraphs, image_count, table_count) = parse_document(&document);
    let chapters = split_chapters(paragraphs);

    if chapters.is_empty() {
        return Err(parse_error("DOCX 没有可导入的正文"));
    }

    let mut warnings = Vec::new();

    if image_count > 0 {
        warnings.push(format!("DOCX 中的 {image_count} 张图片未导入。"));
    }

    if table_count > 0 {
        warnings.push(format!(
            "DOCX 中的 {table_count} 个表格按普通段落导入，表格结构可能丢失。"
        ));
    }

    let title = core_title
        .as_deref()
        .map(clean_text)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .map(clean_text)
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_else(|| "未命名文档".to_string());

    Ok(ParsedDocx {
        title: truncate_chars(title, 500),
        authors: core_authors,
        chapters,
        warnings,
    })
}

fn ensure_limits(archive: &mut ZipArchive<File>) -> Result<(), AppError> {
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(parse_error("DOCX 条目数量超过上限"));
    }

    let mut total = 0u64;

    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(zip_error)?;
        total = total.saturating_add(entry.size());
    }

    if total > MAX_TOTAL_UNCOMPRESSED {
        return Err(parse_error("DOCX 解压后体积超过上限"));
    }

    Ok(())
}

fn read_entry(archive: &mut ZipArchive<File>, name: &str) -> Result<String, AppError> {
    let mut entry = archive
        .by_name(name)
        .map_err(|error| parse_error(format!("缺少或无法读取 {name}（{error}）")))?;

    if entry.size() > MAX_XML_BYTES {
        return Err(parse_error(format!("{name} 超过解析上限")));
    }

    let mut bytes = Vec::new();
    entry
        .by_ref()
        .take(MAX_XML_BYTES + 1)
        .read_to_end(&mut bytes)?;

    if bytes.len() as u64 > MAX_XML_BYTES {
        return Err(parse_error(format!("{name} 超过解析上限")));
    }

    String::from_utf8(bytes).map_err(|_| parse_error(format!("{name} 不是 UTF-8")))
}

fn parse_core_properties(xml: &str) -> (Option<String>, Vec<String>) {
    let mut reader = Reader::from_str(xml);
    let mut title = None;
    let mut authors = Vec::new();
    let mut field = "";
    let mut buffer = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_tag(name, b"title") || is_tag(name, b"creator") {
                    field = if is_tag(name, b"title") {
                        "title"
                    } else {
                        "creator"
                    };
                    buffer.clear();
                }
            }
            Ok(Event::Text(text)) => {
                if !field.is_empty() {
                    buffer.push_str(&decode_text(&text));
                }
            }
            Ok(Event::End(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_tag(name, b"title") && field == "title" {
                    let value = clean_text(&buffer);

                    if !value.is_empty() {
                        title = Some(value);
                    }

                    field = "";
                } else if is_tag(name, b"creator") && field == "creator" {
                    let value = clean_text(&buffer);

                    if !value.is_empty() {
                        authors.push(truncate_chars(value, 200));
                    }

                    field = "";
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    (title, authors)
}

fn parse_document(xml: &str) -> (Vec<DocxParagraph>, usize, usize) {
    let mut reader = Reader::from_str(xml);
    let mut paragraphs = Vec::new();
    let mut current: Option<DocxParagraph> = None;
    let mut current_run: Option<DocxRun> = None;
    let mut in_text = false;
    let mut text_buffer = String::new();
    let mut in_run_props = false;
    let mut image_count = 0usize;
    let mut table_count = 0usize;

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_tag(name, b"p") {
                    current = Some(DocxParagraph::default());
                } else if is_tag(name, b"pStyle") {
                    if let Some(style) = attr_value(&event, "val") {
                        if let Some(paragraph) = current.as_mut() {
                            paragraph.style = Some(style);
                        }
                    }
                } else if is_tag(name, b"numPr") {
                    if let Some(paragraph) = current.as_mut() {
                        paragraph.is_list = true;
                    }
                } else if is_tag(name, b"r") {
                    current_run = Some(DocxRun::default());
                } else if is_tag(name, b"rPr") {
                    in_run_props = true;
                } else if is_tag(name, b"b") {
                    if in_run_props {
                        if let Some(run) = current_run.as_mut() {
                            run.bold = true;
                        }
                    }
                } else if is_tag(name, b"i") {
                    if in_run_props {
                        if let Some(run) = current_run.as_mut() {
                            run.italic = true;
                        }
                    }
                } else if is_tag(name, b"strike") {
                    if in_run_props {
                        if let Some(run) = current_run.as_mut() {
                            run.strike = true;
                        }
                    }
                } else if is_tag(name, b"t") {
                    in_text = true;
                    text_buffer.clear();
                } else if is_tag(name, b"tbl") {
                    table_count += 1;
                } else if is_tag(name, b"drawing") || is_tag(name, b"pict") {
                    image_count += 1;
                }
            }
            Ok(Event::Empty(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_tag(name, b"pStyle") {
                    if let Some(style) = attr_value(&event, "val") {
                        if let Some(paragraph) = current.as_mut() {
                            paragraph.style = Some(style);
                        }
                    }
                } else if is_tag(name, b"b") {
                    if in_run_props {
                        if let Some(run) = current_run.as_mut() {
                            run.bold = true;
                        }
                    }
                } else if is_tag(name, b"i") {
                    if in_run_props {
                        if let Some(run) = current_run.as_mut() {
                            run.italic = true;
                        }
                    }
                } else if is_tag(name, b"strike") {
                    if in_run_props {
                        if let Some(run) = current_run.as_mut() {
                            run.strike = true;
                        }
                    }
                } else if is_tag(name, b"br") {
                    append_text(&mut current_run, &mut current, "\n");
                } else if is_tag(name, b"tab") {
                    append_text(&mut current_run, &mut current, "\t");
                } else if is_tag(name, b"drawing") || is_tag(name, b"pict") {
                    image_count += 1;
                }
            }
            Ok(Event::Text(text)) => {
                if in_text {
                    text_buffer.push_str(&decode_text(&text));
                }
            }
            Ok(Event::End(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_tag(name, b"t") {
                    if !text_buffer.is_empty() {
                        append_text(&mut current_run, &mut current, &text_buffer);
                    }

                    text_buffer.clear();
                    in_text = false;
                } else if is_tag(name, b"r") {
                    if let Some(run) = current_run.take() {
                        if let Some(paragraph) = current.as_mut() {
                            if !run.text.is_empty() {
                                paragraph.text.push_str(&run.text);
                                paragraph.runs.push(run);
                            }
                        }
                    }
                } else if is_tag(name, b"rPr") {
                    in_run_props = false;
                } else if is_tag(name, b"p") {
                    if let Some(mut paragraph) = current.take() {
                        paragraph.text = paragraph.text.trim().to_string();

                        if !paragraph.text.is_empty() {
                            paragraphs.push(paragraph);
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    (paragraphs, image_count, table_count)
}

fn append_text(run: &mut Option<DocxRun>, paragraph: &mut Option<DocxParagraph>, value: &str) {
    if let Some(run) = run.as_mut() {
        run.text.push_str(value);
        return;
    }

    if let Some(paragraph) = paragraph.as_mut() {
        paragraph.text.push_str(value);
    }
}

fn split_chapters(paragraphs: Vec<DocxParagraph>) -> Vec<ParsedDocxChapter> {
    if paragraphs.is_empty() {
        return Vec::new();
    }

    let mut starts: Vec<usize> = paragraphs
        .iter()
        .enumerate()
        .filter(|(_, paragraph)| heading_level(paragraph) == Some(1))
        .map(|(index, _)| index)
        .collect();

    if starts.is_empty() {
        starts = paragraphs
            .iter()
            .enumerate()
            .filter(|(_, paragraph)| is_heading(&paragraph.text))
            .map(|(index, _)| index)
            .collect();
    }

    if starts.is_empty() {
        return vec![ParsedDocxChapter {
            title: "全文".to_string(),
            markdown: render_paragraphs(&paragraphs),
        }];
    }

    let mut chapters = Vec::new();

    for (index, start) in starts.iter().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(paragraphs.len());
        let title = paragraphs[*start].text.clone();

        if title.is_empty() {
            continue;
        }

        let body = render_paragraphs(&paragraphs[start + 1..end]);

        if body.is_empty() {
            continue;
        }

        chapters.push(ParsedDocxChapter {
            title: truncate_chars(title, 200),
            markdown: body,
        });

        if chapters.len() >= MAX_CHAPTERS {
            break;
        }
    }

    chapters
}

fn render_paragraphs(paragraphs: &[DocxParagraph]) -> String {
    paragraphs
        .iter()
        .map(render_paragraph)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn render_paragraph(paragraph: &DocxParagraph) -> String {
    let text = if paragraph.runs.is_empty() {
        paragraph.text.trim().to_string()
    } else {
        paragraph
            .runs
            .iter()
            .map(render_run)
            .collect::<String>()
            .trim()
            .to_string()
    };

    if text.is_empty() {
        return String::new();
    }

    if let Some(level) = heading_level(paragraph) {
        if level > 1 {
            return format!("{} {}", "#".repeat(level as usize), text);
        }
    }

    if paragraph.is_list {
        return format!("- {text}");
    }

    text
}

fn render_run(run: &DocxRun) -> String {
    if run.text.is_empty() {
        return String::new();
    }

    let mut value = escape_markdown(&run.text);

    if run.strike {
        value = format!("~~{value}~~");
    }

    if run.italic {
        value = format!("*{value}*");
    }

    if run.bold {
        value = format!("**{value}**");
    }

    value
}

fn heading_level(paragraph: &DocxParagraph) -> Option<u8> {
    let style = paragraph.style.as_deref()?;
    let normalized = style.to_ascii_lowercase().replace(' ', "");

    if normalized == "title" {
        return Some(1);
    }

    if let Some(rest) = normalized.strip_prefix("heading") {
        if let Ok(level) = rest.parse::<u8>() {
            if (1..=6).contains(&level) {
                return Some(level);
            }
        }
    }

    if let Some(rest) = normalized.strip_prefix("标题") {
        if let Ok(level) = rest.parse::<u8>() {
            if (1..=6).contains(&level) {
                return Some(level);
            }
        }
    }

    if normalized.len() == 1 {
        if let Ok(level) = normalized.parse::<u8>() {
            if (1..=6).contains(&level) {
                return Some(level);
            }
        }
    }

    None
}

fn escape_markdown(value: &str) -> String {
    let mut output = String::with_capacity(value.len());

    for character in value.chars() {
        if matches!(
            character,
            '\\' | '*' | '_' | '[' | ']' | '`' | '<' | '>' | '#'
        ) {
            output.push('\\');
        }

        output.push(character);
    }

    output
}

fn is_tag(name: &[u8], expected: &[u8]) -> bool {
    local_name(name) == expected
}

fn local_name(name: &[u8]) -> &[u8] {
    match name.iter().rposition(|byte| *byte == b':') {
        Some(index) => &name[index + 1..],
        None => name,
    }
}

fn attr_value(event: &BytesStart<'_>, name: &str) -> Option<String> {
    for attribute in event.attributes().flatten() {
        if local_name(attribute.key.as_ref()).eq_ignore_ascii_case(name.as_bytes()) {
            return Some(match attribute.unescape_value() {
                Ok(value) => value.into_owned(),
                Err(_) => String::from_utf8_lossy(&attribute.value).into_owned(),
            });
        }
    }

    None
}

fn decode_text(text: &BytesText<'_>) -> String {
    let decoded = match text.decode() {
        Ok(value) => value.into_owned(),
        Err(_) => return String::new(),
    };

    match quick_xml::escape::unescape(&decoded) {
        Ok(value) => value.into_owned(),
        Err(_) => decoded,
    }
}

fn clean_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_chars(value: String, max: usize) -> String {
    if value.chars().count() > max {
        value.chars().take(max).collect()
    } else {
        value
    }
}

fn zip_error(error: ZipError) -> AppError {
    parse_error(format!("不是有效的 DOCX：{error}"))
}

fn parse_error(message: impl Into<String>) -> AppError {
    AppError::business("BOOK_PARSE_FAILED", message)
}

#[cfg(test)]
#[path = "docx_tests.rs"]
mod tests;
