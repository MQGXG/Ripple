//! 写作作品的 DOCX 导出编排。
//!
//! 正文由 Rust 按 `document_ids` 顺序从数据库读取，前端只传章节 ID 和导出元信息，
//! 避免整本 JSON 过 IPC。

use std::collections::HashSet;
use std::path::PathBuf;

use sqlx::SqlitePool;

use crate::domain::document_render::{Block, Inline, RenderDocument};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::export::docx;
use crate::infrastructure::export::tiptap;
use crate::infrastructure::filesystem::layout::StorageLayout;

const MAX_CHAPTERS: usize = 5_000;
const MAX_PATH_CHARS: usize = 4_096;

#[derive(Debug, Clone)]
pub struct ExportDocxInput {
    pub path: String,
    /// 按导出顺序排列的章节 ID。
    pub document_ids: Vec<String>,
    /// 作品标题；单章导出可为空。
    pub title: Option<String>,
    pub author: Option<String>,
    pub subtitle: Option<String>,
    /// 是否把每章标题渲染为 Heading 1。
    pub include_chapter_titles: bool,
    /// 正文标题整体顺延的级数，通常为 1。
    pub heading_offset: u8,
    /// 章节之间是否插入分页符。
    pub page_break_between: bool,
}

pub struct ExportDocxResult {
    pub path: String,
    pub bytes: u64,
    pub chapters: usize,
    pub warnings: Vec<String>,
}

pub struct DocumentExportService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> DocumentExportService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    pub async fn export_docx(&self, input: ExportDocxInput) -> Result<ExportDocxResult, AppError> {
        let target = validate_docx_path(&input.path)?;

        if input.document_ids.is_empty() {
            return Err(export_error("没有可导出的章节"));
        }

        if input.document_ids.len() > MAX_CHAPTERS {
            return Err(export_error(format!("一次最多导出 {MAX_CHAPTERS} 个章节")));
        }

        let repository = DocumentRepository::new(self.pool);
        let mut blocks: Vec<Block> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();

        for (index, id) in input.document_ids.iter().enumerate() {
            let id = id.trim();

            if id.is_empty() {
                return Err(export_error("导出章节 ID 为空"));
            }

            if !seen.insert(id.to_string()) {
                return Err(export_error("导出章节重复，请刷新后重试"));
            }

            let document = repository
                .get(id)
                .await?
                .ok_or_else(|| export_error("导出的章节不存在或已被删除"))?;

            if index > 0 && input.page_break_between {
                blocks.push(Block::PageBreak);
            }

            if input.include_chapter_titles {
                blocks.push(Block::Heading {
                    level: 1,
                    inlines: vec![Inline::text(document.title.clone())],
                });
            }

            let content: serde_json::Value = match serde_json::from_str(&document.content_json) {
                Ok(value) => value,
                Err(_) => {
                    warnings.push(format!("{}：章节内容已损坏，已跳过正文", document.title));
                    continue;
                }
            };

            let parsed = tiptap::parse_document(&content, input.heading_offset);

            for warning in parsed.warnings {
                warnings.push(format!("{}：{warning}", document.title));
            }

            blocks.extend(parsed.blocks);
        }

        let render_document = RenderDocument {
            title: clean_optional(input.title),
            author: clean_optional(input.author),
            subtitle: clean_optional(input.subtitle),
            blocks,
        };

        let rendered = docx::render(&render_document, self.storage)?;

        for warning in rendered.warnings {
            warnings.push(warning);
        }

        let warnings = deduplicate(warnings);

        std::fs::write(&target, &rendered.bytes).map_err(|_| export_error("写入 DOCX 文件失败"))?;

        Ok(ExportDocxResult {
            path: target.to_string_lossy().into_owned(),
            bytes: rendered.bytes.len() as u64,
            chapters: input.document_ids.len(),
            warnings,
        })
    }
}

fn validate_docx_path(path: &str) -> Result<PathBuf, AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() {
        return Err(export_error("导出路径为空"));
    }

    if trimmed.chars().count() > MAX_PATH_CHARS {
        return Err(export_error("导出路径过长"));
    }

    let target = PathBuf::from(trimmed);
    let extension = target
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if extension != "docx" {
        return Err(export_error("仅支持导出 .docx 文件"));
    }

    let parent = target
        .parent()
        .ok_or_else(|| export_error("导出目录不存在"))?;

    if !parent.is_dir() {
        return Err(export_error("导出目录不存在"));
    }

    Ok(target)
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn deduplicate(warnings: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();

    warnings
        .into_iter()
        .filter(|warning| seen.insert(warning.clone()))
        .collect()
}

fn export_error(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_EXPORT_FAILED", message)
}

#[cfg(test)]
#[path = "document_export_tests.rs"]
mod tests;
