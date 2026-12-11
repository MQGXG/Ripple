//! 写作作品的 EPUB 导出编排。
//!
//! 正文由 Rust 按 `document_ids` 顺序读取，前端只传章节 ID 与卷标题，
//! 避免整本 JSON 走 IPC。

use std::collections::{HashMap, HashSet};

use sqlx::SqlitePool;

use crate::application::export_file::{export_error, validate_export_path, write_atomic};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::export::epub::{self, EpubChapter, EpubDocument};
use crate::infrastructure::export::tiptap;
use crate::infrastructure::filesystem::layout::StorageLayout;

const MAX_CHAPTERS: usize = 5_000;
const MAX_TITLE_CHARS: usize = 200;

pub struct ExportEpubInput {
    pub path: String,
    /// 按导出顺序排列的章节 ID。
    pub document_ids: Vec<String>,
    pub title: Option<String>,
    pub author: Option<String>,
    /// 根文件夹 ID → 卷标题；为空表示不分组。
    pub volume_titles: HashMap<String, String>,
}

#[derive(Debug)]
pub struct ExportEpubResult {
    pub path: String,
    pub bytes: u64,
    pub chapters: usize,
    pub warnings: Vec<String>,
}

pub struct EpubExportService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> EpubExportService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    pub async fn export(&self, input: ExportEpubInput) -> Result<ExportEpubResult, AppError> {
        let target = validate_export_path(&input.path, "epub")?;

        if input.document_ids.is_empty() {
            return Err(export_error("没有可导出的章节"));
        }

        if input.document_ids.len() > MAX_CHAPTERS {
            return Err(export_error(format!("一次最多导出 {MAX_CHAPTERS} 个章节")));
        }

        let mut ids = Vec::with_capacity(input.document_ids.len());
        let mut seen: HashSet<String> = HashSet::new();

        for id in &input.document_ids {
            let id = id.trim();

            if id.is_empty() {
                return Err(export_error("导出章节 ID 为空"));
            }

            if !seen.insert(id.to_string()) {
                return Err(export_error("导出章节重复，请刷新后重试"));
            }

            ids.push(id.to_string());
        }

        let documents = DocumentRepository::new(self.pool)
            .get_many(&ids)
            .await?
            .into_iter()
            .map(|document| document.ok_or_else(|| export_error("导出的章节不存在或已被删除")))
            .collect::<Result<Vec<_>, _>>()?;

        let mut chapters = Vec::with_capacity(documents.len());
        let mut warnings = Vec::new();

        for document in &documents {
            let content: serde_json::Value = match serde_json::from_str(&document.content_json) {
                Ok(value) => value,
                Err(_) => {
                    warnings.push(format!("{}：章节内容已损坏，已跳过正文", document.title));
                    continue;
                }
            };

            let parsed = tiptap::parse_document(&content, 1);

            for warning in parsed.warnings {
                warnings.push(format!("{}：{warning}", document.title));
            }

            chapters.push(EpubChapter {
                title: document.title.clone(),
                volume_title: document
                    .folder_id
                    .as_ref()
                    .and_then(|id| input.volume_titles.get(id))
                    .map(|title| title.trim().to_string())
                    .filter(|title| !title.is_empty()),
                blocks: parsed.blocks,
            });
        }

        let title = input
            .title
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.chars().take(MAX_TITLE_CHARS).collect::<String>())
            .unwrap_or_else(|| "未命名作品".to_string());
        let document = EpubDocument {
            title,
            author: input
                .author
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            language: "zh-CN".to_string(),
            chapters,
        };
        let rendered = epub::render(&document, self.storage)?;

        for warning in rendered.warnings {
            warnings.push(warning);
        }

        write_atomic(&target, &rendered.bytes)?;

        Ok(ExportEpubResult {
            path: target.to_string_lossy().into_owned(),
            bytes: rendered.bytes.len() as u64,
            chapters: rendered.chapters,
            warnings: deduplicate(warnings),
        })
    }
}

fn deduplicate(warnings: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();

    warnings
        .into_iter()
        .filter(|warning| seen.insert(warning.clone()))
        .collect()
}

#[cfg(test)]
#[path = "epub_export_tests.rs"]
mod tests;
