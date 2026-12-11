//! 备忘录文件导入导出。
//!
//! 备忘录是单篇 TipTap 文档，和「作品 + 章节」不同：
//! - 导入 DOCX 时把全部章节合并成一篇，图片占位符直接移除；
//! - 导出 DOCX 时以备忘录标题作为一级标题，正文标题整体顺延一级。

use std::path::Path;

use serde_json::Value;
use sqlx::SqlitePool;

use crate::application::export_file::{export_error, validate_export_path, write_atomic};
use crate::application::memos::MemoService;
use crate::domain::document_render::{Block, Inline, RenderDocument};
use crate::error::AppError;
use crate::infrastructure::export::docx;
use crate::infrastructure::export::epub::{self, EpubChapter, EpubDocument};
use crate::infrastructure::export::tiptap;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::parsers::docx::{
    parse_docx, ParsedDocxChapter, DOCX_IMAGE_PLACEHOLDER_PREFIX,
};

const MAX_IMPORT_BYTES: u64 = 50 * 1024 * 1024;
const MAX_IMPORT_CHARS: usize = 2_000_000;

#[derive(Debug, Clone)]
pub struct MemoFileImport {
    pub title: String,
    pub markdown: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MemoDocxExport {
    pub path: String,
    pub bytes: u64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MemoEpubExport {
    pub path: String,
    pub bytes: u64,
    pub warnings: Vec<String>,
}

/// 解析备忘录可导入文件。当前支持 DOCX。
pub fn parse_memo_file(path: &str) -> Result<MemoFileImport, AppError> {
    let path = path.trim();

    if path.is_empty() {
        return Err(import_error("导入路径为空"));
    }

    let source = Path::new(path);
    let extension = source
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    match extension.as_str() {
        "docx" => parse_docx_memo(source),
        _ => Err(import_error("备忘录仅支持导入 .docx 文件")),
    }
}

fn parse_docx_memo(path: &Path) -> Result<MemoFileImport, AppError> {
    let metadata = std::fs::metadata(path).map_err(|_| import_error("文件不存在或无法读取"))?;

    if metadata.len() > MAX_IMPORT_BYTES {
        return Err(import_error(format!(
            "文件超过 {} MB，无法作为备忘录导入",
            MAX_IMPORT_BYTES / 1024 / 1024
        )));
    }

    let parsed = parse_docx(path)?;
    let mut warnings = parsed.warnings;
    let mut sections = Vec::new();
    let mut removed_images = 0usize;
    let multi_chapter = parsed.chapters.len() > 1;
    let mut current_volume: Option<String> = None;

    for chapter in parsed.chapters {
        let (markdown, removed) = strip_image_placeholders(&chapter.markdown);
        removed_images += removed;

        if multi_chapter {
            append_chapter_heading(&mut sections, &chapter, &mut current_volume);
        }

        let markdown = markdown.trim();

        if !markdown.is_empty() {
            sections.push(markdown.to_string());
        }
    }

    if removed_images > 0 {
        warnings.push(format!(
            "已忽略 {removed_images} 张图片：备忘录暂不支持图片。"
        ));
    }

    let markdown = sections.join("\n\n");

    if markdown.chars().count() > MAX_IMPORT_CHARS {
        return Err(import_error("文件正文超过 200 万字符，无法作为备忘录导入"));
    }

    let title = parsed.title.trim();

    if title.is_empty() {
        return Err(import_error("文档标题为空，无法作为备忘录导入"));
    }

    Ok(MemoFileImport {
        title: title.to_string(),
        markdown,
        warnings,
    })
}

/// 多章文档合并时保留卷 / 章标题，单章文档直接使用正文。
fn append_chapter_heading(
    sections: &mut Vec<String>,
    chapter: &ParsedDocxChapter,
    current_volume: &mut Option<String>,
) {
    let volume = chapter
        .volume_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    if let Some(volume) = volume {
        if current_volume.as_deref() != Some(volume) {
            sections.push(format!("## {volume}"));
            *current_volume = Some(volume.to_string());
        }
    } else {
        *current_volume = None;
    }

    let title = chapter.title.trim();

    if title.is_empty() {
        return;
    }

    let level = if current_volume.is_some() {
        "###"
    } else {
        "##"
    };
    sections.push(format!("{level} {title}"));
}

/// 删除 DOCX 图片占位符，返回处理后的 Markdown 与移除数量。
fn strip_image_placeholders(markdown: &str) -> (String, usize) {
    let mut output = String::with_capacity(markdown.len());
    let mut rest = markdown;
    let mut removed = 0usize;

    while let Some(start) = rest.find("![") {
        let Some(alt_end) = rest[start..].find("](") else {
            break;
        };
        let target_start = start + alt_end + 2;

        if !rest[target_start..].starts_with(DOCX_IMAGE_PLACEHOLDER_PREFIX) {
            output.push_str(&rest[..target_start]);
            rest = &rest[target_start..];
            continue;
        }

        let Some(close) = rest[target_start..].find(')') else {
            break;
        };

        output.push_str(&rest[..start]);
        rest = &rest[target_start + close + 1..];
        removed += 1;
    }

    output.push_str(rest);
    (output, removed)
}

/// 导出备忘录为 DOCX。正文由 Rust 读取，避免整篇 JSON 走 IPC。
pub async fn export_memo_docx(
    pool: &SqlitePool,
    storage: &StorageLayout,
    memo_id: &str,
    path: &str,
) -> Result<MemoDocxExport, AppError> {
    let target = validate_export_path(path, "docx")?;
    let memo = MemoService::new(pool).get(memo_id).await?;

    let content: Value = serde_json::from_str(&memo.content_json)
        .map_err(|_| export_error("备忘录内容已损坏，无法导出"))?;

    let title = memo.title.trim();
    // 标题占一级标题时，正文标题整体顺延一级，避免与标题同级。
    let parsed = tiptap::parse_document(&content, u8::from(!title.is_empty()));
    let mut blocks = Vec::new();

    if !title.is_empty() {
        blocks.push(Block::Heading {
            level: 1,
            inlines: vec![Inline::text(title)],
        });
    }

    blocks.extend(parsed.blocks);

    let document = RenderDocument {
        title: Some(memo.title.clone()),
        author: None,
        subtitle: None,
        blocks,
    };
    let rendered = docx::render(&document, storage)?;

    write_atomic(&target, &rendered.bytes)?;

    Ok(MemoDocxExport {
        path: target.to_string_lossy().into_owned(),
        bytes: rendered.bytes.len() as u64,
        warnings: parsed.warnings,
    })
}

/// 导出备忘录为 EPUB。单章电子书，标题作为章节标题。
pub async fn export_memo_epub(
    pool: &SqlitePool,
    storage: &StorageLayout,
    memo_id: &str,
    path: &str,
) -> Result<MemoEpubExport, AppError> {
    let target = validate_export_path(path, "epub")?;
    let memo = MemoService::new(pool).get(memo_id).await?;

    let content: Value = serde_json::from_str(&memo.content_json)
        .map_err(|_| export_error("备忘录内容已损坏，无法导出"))?;
    let parsed = tiptap::parse_document(&content, 1);
    let title = memo.title.trim().to_string();
    let document = EpubDocument {
        title: title.clone(),
        author: None,
        language: "zh-CN".to_string(),
        chapters: vec![EpubChapter {
            title,
            volume_title: None,
            blocks: parsed.blocks,
        }],
    };
    let rendered = epub::render(&document, storage)?;

    write_atomic(&target, &rendered.bytes)?;

    let mut warnings = parsed.warnings;
    warnings.extend(rendered.warnings);

    Ok(MemoEpubExport {
        path: target.to_string_lossy().into_owned(),
        bytes: rendered.bytes.len() as u64,
        warnings,
    })
}

fn import_error(message: impl Into<String>) -> AppError {
    AppError::business("MEMO_INVALID_INPUT", message)
}

#[cfg(test)]
#[path = "memo_files_tests.rs"]
mod tests;
