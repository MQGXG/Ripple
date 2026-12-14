//! DOCX 章节拆分与标题识别。

use std::ops::Range;

use crate::infrastructure::parsers::txt::is_heading;

use super::{clean_text, truncate_chars, DocxParagraph, DocxTable, MAX_CHAPTERS};

/// 章节切片：只记录标题与正文在段落数组中的范围。
///
/// Markdown 导入（写作区）与 EPUB 导入（书库）各自消费同一份切分结果，
/// 避免两套分章逻辑漂移。
pub(super) struct ChapterSlice {
    pub title: String,
    pub volume_title: Option<String>,
    pub body: Range<usize>,
}

pub(super) fn split_chapter_slices(
    paragraphs: &[DocxParagraph],
) -> (Vec<ChapterSlice>, bool, bool) {
    if paragraphs.is_empty() {
        return (Vec::new(), false, false);
    }

    let h1: Vec<usize> = paragraphs
        .iter()
        .enumerate()
        .filter(|(_, paragraph)| heading_level(paragraph) == Some(1))
        .map(|(index, _)| index)
        .collect();
    let h2: Vec<usize> = paragraphs
        .iter()
        .enumerate()
        .filter(|(_, paragraph)| heading_level(paragraph) == Some(2))
        .map(|(index, _)| index)
        .collect();

    // 同时存在卷标题（H1）与章节标题（H2）时按分卷结构导入。
    if !h2.is_empty()
        && h1
            .iter()
            .any(|&index| is_volume_title(&paragraphs[index].text))
    {
        return split_volume_chapter_slices(paragraphs, &h1, &h2);
    }

    let mut starts = h1;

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
            vec![ChapterSlice {
                title: "全文".to_string(),
                volume_title: None,
                body: 0..paragraphs.len(),
            }],
            false,
            false,
        );
    }

    let mut chapters = Vec::new();
    let mut has_front_matter = false;
    let mut truncated = false;

    // 第一个章节标题之前的内容（作者、简介、序言等）不能丢。
    if starts[0] > 0 && has_content(&paragraphs[..starts[0]]) {
        chapters.push(ChapterSlice {
            title: "前言".to_string(),
            volume_title: None,
            body: 0..starts[0],
        });
        has_front_matter = true;
    }

    for (index, start) in starts.iter().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(paragraphs.len());
        let title = paragraphs[*start].text.clone();

        if title.is_empty() {
            continue;
        }

        // 只有标题、没有正文的章节也保留，避免卷标题或分卷标题丢失。
        chapters.push(ChapterSlice {
            title: truncate_chars(title, 200),
            volume_title: None,
            body: (start + 1)..end,
        });

        if chapters.len() >= MAX_CHAPTERS {
            truncated = starts.get(index + 1).is_some();
            break;
        }
    }

    (chapters, has_front_matter, truncated)
}

fn split_volume_chapter_slices(
    paragraphs: &[DocxParagraph],
    h1: &[usize],
    h2: &[usize],
) -> (Vec<ChapterSlice>, bool, bool) {
    let mut entries: Vec<(usize, ChapterSlice)> = Vec::new();
    let mut has_front_matter = false;

    let first_boundary = h1
        .first()
        .copied()
        .unwrap_or(usize::MAX)
        .min(h2.first().copied().unwrap_or(usize::MAX));

    if first_boundary != usize::MAX
        && first_boundary > 0
        && has_content(&paragraphs[..first_boundary])
    {
        entries.push((
            0,
            ChapterSlice {
                title: "前言".to_string(),
                volume_title: None,
                body: 0..first_boundary,
            },
        ));
        has_front_matter = true;
    }

    // 卷标题与第一个章节标题之间的导语。
    for (index, &start) in h1.iter().enumerate() {
        if !is_volume_title(&paragraphs[start].text) {
            continue;
        }

        let volume_title = paragraphs[start].text.trim().to_string();
        let next_h1 = h1.get(index + 1).copied().unwrap_or(paragraphs.len());
        let first_chapter = h2
            .iter()
            .find(|&&item| item > start && item < next_h1)
            .copied();
        let intro_end = first_chapter.unwrap_or(next_h1);

        if intro_end > start + 1 && has_content(&paragraphs[start + 1..intro_end]) {
            entries.push((
                start + 1,
                ChapterSlice {
                    title: truncate_chars(volume_title.clone(), 200),
                    volume_title: Some(truncate_chars(volume_title, 200)),
                    body: (start + 1)..intro_end,
                },
            ));
        }
    }

    for (index, &start) in h2.iter().enumerate() {
        let title = paragraphs[start].text.clone();

        if title.is_empty() {
            continue;
        }

        let next_h2 = h2.get(index + 1).copied().unwrap_or(paragraphs.len());
        let next_h1 = h1
            .iter()
            .find(|&&item| item > start)
            .copied()
            .unwrap_or(paragraphs.len());
        let end = next_h2.min(next_h1);
        let volume_title = h1
            .iter()
            .rev()
            .find(|&&item| item < start)
            .filter(|&&item| is_volume_title(&paragraphs[item].text))
            .map(|&item| paragraphs[item].text.trim().to_string());

        entries.push((
            start,
            ChapterSlice {
                title: truncate_chars(title, 200),
                volume_title: volume_title.map(|value| truncate_chars(value, 200)),
                body: (start + 1)..end,
            },
        ));
    }

    entries.sort_by_key(|(index, _)| *index);

    let mut chapters = Vec::new();
    let mut truncated = false;

    for (_, chapter) in entries {
        if chapters.len() >= MAX_CHAPTERS {
            truncated = true;
            break;
        }

        chapters.push(chapter);
    }

    (chapters, has_front_matter, truncated)
}

/// 段落是否包含可输出内容。
///
/// 与 Markdown 渲染口径保持一致：有文字、有图片、或有非空表格行才算内容，
/// 用于判断前言 / 卷导语是否值得单独成章。
fn has_content(paragraphs: &[DocxParagraph]) -> bool {
    paragraphs.iter().any(|paragraph| {
        !paragraph.text.trim().is_empty()
            || paragraph.image.is_some()
            || paragraph.table.as_deref().is_some_and(table_has_content)
    })
}

fn table_has_content(table: &DocxTable) -> bool {
    // `render_table` 只在所有行都为空时返回空串，口径与这里一致。
    table.rows.iter().any(|row| !row.is_empty())
}

fn is_volume_title(text: &str) -> bool {
    let trimmed = text.trim();

    if trimmed.is_empty() {
        return false;
    }

    let lowered = trimmed.to_ascii_lowercase();

    if ["volume", "book", "part"]
        .iter()
        .any(|prefix| lowered.starts_with(prefix))
    {
        return true;
    }

    if let Some(rest) = trimmed.strip_prefix('第') {
        if rest.chars().take(12).any(|value| "卷部篇".contains(value)) {
            return true;
        }
    }

    trimmed.ends_with('卷') || trimmed.ends_with('部') || trimmed.ends_with('篇')
}

pub(super) fn heading_level(paragraph: &DocxParagraph) -> Option<u8> {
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

pub(super) fn normalized_style_name(paragraph: &DocxParagraph) -> Option<String> {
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
pub(super) fn extract_style_title(
    paragraphs: Vec<DocxParagraph>,
) -> (Vec<DocxParagraph>, Option<String>) {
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
