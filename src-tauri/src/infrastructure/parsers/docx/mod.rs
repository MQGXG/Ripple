mod body;
mod drawing;
mod images;
mod links;
mod numbering;
mod styles;

use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::{BytesStart, BytesText, Event};
use quick_xml::Reader;
use zip::result::ZipError;
use zip::ZipArchive;

use crate::error::AppError;
use crate::infrastructure::parsers::txt::is_heading;

use self::body::parse_document;
pub use self::images::{extract_docx_images, ImportedDocxImage};
use self::links::parse_relationships;
use self::numbering::parse_numbering;
use self::styles::parse_styles;

const MAX_DOCX_BYTES: u64 = 50 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 10_000;
const MAX_TOTAL_UNCOMPRESSED: u64 = 1024 * 1024 * 1024;
const MAX_XML_BYTES: u64 = 64 * 1024 * 1024;
const MAX_CHAPTERS: usize = 5_000;
const WORD_NAMESPACE: &[u8] = b"http://schemas.openxmlformats.org/wordprocessingml/2006/main";
/// DOCX 图片占位符前缀。提交导入时替换为资料库附件路径。
pub const DOCX_IMAGE_PLACEHOLDER_PREFIX: &str = "attachments/__docx_import__/";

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
    style_name: Option<String>,
    outline_level: Option<u8>,
    runs: Vec<DocxRun>,
    text: String,
    list: Option<DocxList>,
    num_id: Option<String>,
    list_level: u8,
    left_indent: Option<u32>,
    table: Option<Box<DocxTable>>,
    image: Option<DocxImage>,
}

struct DocxTable {
    rows: Vec<Vec<Vec<DocxParagraph>>>,
}

struct DocxImage {
    placeholder: String,
    alt: String,
}

#[derive(Debug, Clone)]
struct DocxList {
    ordered: bool,
    level: u8,
    start: u32,
}

#[derive(Default)]
struct DocxRun {
    text: String,
    bold: bool,
    italic: bool,
    strike: bool,
    link: Option<String>,
}

/// 解析 DOCX 正文为章节 Markdown。
/// 只读取正文、编号、关系与核心属性，不执行宏或外部关系。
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
    let relationships = read_entry(&mut archive, "word/_rels/document.xml.rels")
        .ok()
        .map(|xml| parse_relationships(&xml))
        .unwrap_or_default();
    let numbering = read_entry(&mut archive, "word/numbering.xml")
        .ok()
        .map(|xml| parse_numbering(&xml))
        .unwrap_or_default();
    let styles = read_entry(&mut archive, "word/styles.xml")
        .ok()
        .map(|xml| parse_styles(&xml))
        .unwrap_or_default();
    let (core_title, core_authors) = core
        .as_deref()
        .map(parse_core_properties)
        .unwrap_or_default();

    let parsed = parse_document(&document, &relationships, &numbering, &styles)?;
    let (paragraphs, style_title) = extract_style_title(parsed.paragraphs);
    let (chapters, has_front_matter, truncated) = split_chapters(paragraphs);

    if chapters.is_empty() {
        return Err(parse_error("DOCX 没有可导入的正文"));
    }

    let mut warnings = parsed.warnings;

    if has_front_matter {
        warnings.push("首个章节标题前的内容已作为「前言」导入。".to_string());
    }

    if truncated {
        warnings.push(format!("DOCX 章节数超过 {MAX_CHAPTERS}，后续章节已截断。"));
    }

    let title = core_title
        .as_deref()
        .map(clean_text)
        .filter(|value| !value.is_empty())
        .or(style_title)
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
        warnings: deduplicate(warnings),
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

fn split_chapters(paragraphs: Vec<DocxParagraph>) -> (Vec<ParsedDocxChapter>, bool, bool) {
    if paragraphs.is_empty() {
        return (Vec::new(), false, false);
    }

    let mut starts: Vec<usize> = paragraphs
        .iter()
        .enumerate()
        .filter(|(_, paragraph)| heading_level(paragraph) == Some(1))
        .map(|(index, _)| index)
        .collect();

    if starts.is_empty() {
        // 没有 Heading 1 时，退回到文档中出现的最浅标题级别，
        // 兼容只用 Heading 2 / 标题 2 表示章节的文档。
        if let Some(level) = paragraphs.iter().filter_map(heading_level).min() {
            if level > 1 {
                starts = paragraphs
                    .iter()
                    .enumerate()
                    .filter(|(_, paragraph)| heading_level(paragraph) == Some(level))
                    .map(|(index, _)| index)
                    .collect();
            }
        }
    }

    if starts.is_empty() {
        starts = paragraphs
            .iter()
            .enumerate()
            .filter(|(_, paragraph)| is_heading(&paragraph.text))
            .map(|(index, _)| index)
            .collect();
    }

    if starts.is_empty() {
        return (
            vec![ParsedDocxChapter {
                title: "全文".to_string(),
                markdown: render_paragraphs(&paragraphs),
            }],
            false,
            false,
        );
    }

    let mut chapters = Vec::new();
    let mut has_front_matter = false;
    let mut truncated = false;

    // 第一个章节标题之前的内容（作者、简介、序言等）不能丢。
    if starts[0] > 0 {
        let markdown = render_paragraphs(&paragraphs[..starts[0]]);

        if !markdown.trim().is_empty() {
            chapters.push(ParsedDocxChapter {
                title: "前言".to_string(),
                markdown,
            });
            has_front_matter = true;
        }
    }

    for (index, start) in starts.iter().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(paragraphs.len());
        let title = paragraphs[*start].text.clone();

        if title.is_empty() {
            continue;
        }

        let body = render_paragraphs(&paragraphs[start + 1..end]);

        // 只有标题、没有正文的章节也保留，避免卷标题或分卷标题丢失。
        chapters.push(ParsedDocxChapter {
            title: truncate_chars(title, 200),
            markdown: body,
        });

        if chapters.len() >= MAX_CHAPTERS {
            truncated = starts.get(index + 1).is_some();
            break;
        }
    }

    (chapters, has_front_matter, truncated)
}

fn render_paragraphs(paragraphs: &[DocxParagraph]) -> String {
    let mut output = String::new();
    let mut previous_list: Option<DocxList> = None;

    for paragraph in paragraphs {
        let continuation = continuation_level(paragraph, previous_list.as_ref());
        let mut rendered = render_paragraph(paragraph);

        if rendered.is_empty() {
            previous_list = None;
            continue;
        }

        if let Some(level) = continuation {
            rendered = format!("{}{}", "    ".repeat(level as usize + 1), rendered);
        }

        let current_list = paragraph.list.clone();

        if !output.is_empty() {
            let separator = if continuation.is_some() && previous_list.is_some() {
                // 列表项续段紧跟列表项，不能插入空行。
                "\n"
            } else {
                match (previous_list.as_ref(), current_list.as_ref()) {
                    // 连续列表项之间只用换行，避免 Markdown 把每一项当成独立列表。
                    (Some(previous), Some(current))
                        if current.level > previous.level
                            || (current.level == previous.level
                                && current.ordered == previous.ordered) =>
                    {
                        "\n"
                    }
                    _ => "\n\n",
                }
            };

            output.push_str(separator);
        }

        output.push_str(&rendered);

        if let Some(list) = current_list {
            previous_list = Some(list);
        } else if continuation.is_none() {
            previous_list = None;
        }
    }

    output
}

fn continuation_level(paragraph: &DocxParagraph, previous: Option<&DocxList>) -> Option<u8> {
    let list = previous?;

    if paragraph.list.is_some() {
        return None;
    }

    let indent = paragraph.left_indent.unwrap_or(0);
    let list_style = matches!(
        normalized_style_name(paragraph).as_deref(),
        Some("listparagraph") | Some("列表段落")
    );

    if indent < 420 && !list_style {
        return None;
    }

    let level = if indent >= 420 {
        ((indent / 420).saturating_sub(1)).min(8) as u8
    } else {
        list.level
    };

    Some(level)
}

fn render_paragraph(paragraph: &DocxParagraph) -> String {
    if let Some(table) = &paragraph.table {
        return render_table(table);
    }

    let text = render_paragraph_text(paragraph);

    if let Some(image) = &paragraph.image {
        let markdown = render_image_markdown(image);

        return if text.is_empty() {
            markdown
        } else {
            format!("{markdown}\n\n{text}")
        };
    }

    if text.is_empty() {
        return String::new();
    }

    if let Some(level) = heading_level(paragraph) {
        if level > 1 {
            return format!("{} {}", "#".repeat(level as usize), text);
        }
    }

    if let Some(list) = &paragraph.list {
        // Markdown 嵌套列表需要足够的缩进；4 个空格在有序/无序列表中都能稳定识别。
        let indent = "    ".repeat(list.level as usize);
        let marker = if list.ordered {
            format!("{}. ", list.start.max(1))
        } else {
            "- ".to_string()
        };

        return format!("{indent}{marker}{text}");
    }

    text
}

/// 只渲染行内内容，不添加标题 / 列表等块级标记，供表格单元格复用。
fn render_paragraph_text(paragraph: &DocxParagraph) -> String {
    if paragraph.runs.is_empty() {
        paragraph.text.trim().to_string()
    } else {
        paragraph
            .runs
            .iter()
            .map(render_run)
            .collect::<String>()
            .trim()
            .to_string()
    }
}

fn render_table(table: &DocxTable) -> String {
    let columns = table.rows.iter().map(Vec::len).max().unwrap_or(0);

    if columns == 0 {
        return String::new();
    }

    let mut rows: Vec<Vec<String>> = table
        .rows
        .iter()
        .map(|row| {
            let mut cells: Vec<String> = row
                .iter()
                .map(|cell| escape_table_cell(&render_cell_text(cell)))
                .collect();

            cells.resize(columns, String::new());
            cells
        })
        .collect();

    let header = rows.remove(0);
    let separator = vec!["---".to_string(); columns].join(" | ");
    let mut output = format!("| {} |\n| {} |", header.join(" | "), separator);

    for row in rows {
        output.push_str(&format!("\n| {} |", row.join(" | ")));
    }

    output
}

fn render_cell_text(paragraphs: &[DocxParagraph]) -> String {
    paragraphs
        .iter()
        .flat_map(|paragraph| {
            let mut parts = Vec::new();

            if let Some(image) = &paragraph.image {
                parts.push(render_image_markdown(image));
            }

            let text = render_paragraph_text(paragraph);

            if !text.is_empty() {
                parts.push(text);
            }

            parts
        })
        .collect::<Vec<_>>()
        .join("<br>")
}

fn render_image_markdown(image: &DocxImage) -> String {
    let alt = image.alt.replace('[', "\\[").replace(']', "\\]");

    format!("![{alt}]({})", image.placeholder)
}

fn escape_table_cell(value: &str) -> String {
    value.replace('|', "\\|").replace('\n', "<br>")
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

    if let Some(link) = &run.link {
        return format!("[{value}]({})", escape_link_target(link));
    }

    value
}

fn escape_link_target(value: &str) -> String {
    value
        .replace(' ', "%20")
        .replace('(', "%28")
        .replace(')', "%29")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace('\\', "%5C")
}

fn heading_level(paragraph: &DocxParagraph) -> Option<u8> {
    if let Some(outline) = paragraph.outline_level {
        return Some((outline + 1).min(6));
    }

    let normalized = normalized_style_name(paragraph)?;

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

fn normalized_style_name(paragraph: &DocxParagraph) -> Option<String> {
    paragraph
        .style_name
        .as_deref()
        .or(paragraph.style.as_deref())
        .map(|value| value.trim().to_ascii_lowercase().replace(' ', ""))
}

fn is_title_style(paragraph: &DocxParagraph) -> bool {
    matches!(
        normalized_style_name(paragraph).as_deref(),
        Some("title") | Some("标题")
    )
}

/// 第一个 Title 样式段落作为文档标题；其余 Title 段落保留为正文，避免误删内容。
fn extract_style_title(paragraphs: Vec<DocxParagraph>) -> (Vec<DocxParagraph>, Option<String>) {
    let mut title = None;
    let mut body = Vec::with_capacity(paragraphs.len());
    let mut before_first_heading = true;

    for paragraph in paragraphs {
        if before_first_heading && title.is_none() && is_title_style(&paragraph) {
            let value = clean_text(&paragraph.text);

            if !value.is_empty() {
                title = Some(value);
            }

            continue;
        }

        if heading_level(&paragraph) == Some(1) {
            before_first_heading = false;
        }

        body.push(paragraph);
    }

    (body, title)
}

fn deduplicate(warnings: Vec<String>) -> Vec<String> {
    let mut unique = Vec::new();

    for warning in warnings {
        if !unique.contains(&warning) {
            unique.push(warning);
        }
    }

    unique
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
mod tests;
