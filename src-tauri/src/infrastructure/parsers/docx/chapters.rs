//! DOCX 章节拆分与标题识别。

use crate::infrastructure::parsers::txt::is_heading;

use super::{
    clean_text, render_paragraphs, truncate_chars, DocxParagraph, ParsedDocxChapter, MAX_CHAPTERS,
};

pub(super) fn split_chapters(
    paragraphs: Vec<DocxParagraph>,
) -> (Vec<ParsedDocxChapter>, bool, bool) {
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
        return split_volume_chapters(&paragraphs, &h1, &h2);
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
            vec![ParsedDocxChapter {
                title: "全文".to_string(),
                markdown: render_paragraphs(&paragraphs),
                volume_title: None,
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
                volume_title: None,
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
            volume_title: None,
        });

        if chapters.len() >= MAX_CHAPTERS {
            truncated = starts.get(index + 1).is_some();
            break;
        }
    }

    (chapters, has_front_matter, truncated)
}

fn split_volume_chapters(
    paragraphs: &[DocxParagraph],
    h1: &[usize],
    h2: &[usize],
) -> (Vec<ParsedDocxChapter>, bool, bool) {
    let mut entries: Vec<(usize, ParsedDocxChapter)> = Vec::new();
    let mut has_front_matter = false;

    let first_boundary = h1
        .first()
        .copied()
        .unwrap_or(usize::MAX)
        .min(h2.first().copied().unwrap_or(usize::MAX));

    if first_boundary != usize::MAX && first_boundary > 0 {
        let markdown = render_paragraphs(&paragraphs[..first_boundary]);

        if !markdown.trim().is_empty() {
            entries.push((
                0,
                ParsedDocxChapter {
                    title: "前言".to_string(),
                    markdown,
                    volume_title: None,
                },
            ));
            has_front_matter = true;
        }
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

        if intro_end > start + 1 {
            let markdown = render_paragraphs(&paragraphs[start + 1..intro_end]);

            if !markdown.trim().is_empty() {
                entries.push((
                    start + 1,
                    ParsedDocxChapter {
                        title: truncate_chars(volume_title.clone(), 200),
                        markdown,
                        volume_title: Some(truncate_chars(volume_title, 200)),
                    },
                ));
            }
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
            ParsedDocxChapter {
                title: truncate_chars(title, 200),
                markdown: render_paragraphs(&paragraphs[start + 1..end]),
                volume_title: volume_title.map(|value| truncate_chars(value, 200)),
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
