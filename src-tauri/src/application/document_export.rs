//! 写作作品的 DOCX 导出编排。
//!
//! 正文由 Rust 按 `document_ids` 顺序从数据库读取，前端只传章节 ID 和导出元信息，
//! 避免整本 JSON 过 IPC。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use sqlx::SqlitePool;

use crate::domain::document_render::{Block, Inline, RenderDocument};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::export::docx;
use crate::infrastructure::export::tiptap;
use crate::infrastructure::filesystem::layout::StorageLayout;

const MAX_CHAPTERS: usize = 5_000;
const MAX_PATH_CHARS: usize = 4_096;
const MAX_VOLUME_TITLE_CHARS: usize = 200;

#[derive(Debug, Clone)]
pub struct ExportDocxInput {
    pub path: String,
    /// 按导出顺序排列的章节 ID。
    pub document_ids: Vec<String>,
    /// 作品标题；单章导出可为空。
    pub title: Option<String>,
    pub author: Option<String>,
    pub subtitle: Option<String>,
    /// 根文件夹 ID → 卷标题；为空表示不输出卷标题。
    pub volume_titles: HashMap<String, String>,
    /// 是否把每章标题渲染为 Heading 1（有卷时自动降为 Heading 2）。
    pub include_chapter_titles: bool,
    /// 正文标题整体顺延的级数，通常为 1。
    pub heading_offset: u8,
    /// 章节之间是否插入分页符。
    pub page_break_between: bool,
    /// 封面单独一页。
    pub cover_page: bool,
    /// 生成目录域（Word 打开时更新）。
    pub include_toc: bool,
    /// 页脚页码。
    pub page_numbers: bool,
    /// 页眉显示作品标题。
    pub header_title: bool,
    /// 页边距，twips。
    pub margin_twips: u32,
    /// 正文字号，半磅。
    pub body_size_half_points: u32,
    /// 正文行距，240 = 单倍。
    pub line_spacing: u32,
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

        // 一次性按 ID 批量读取，避免 5000 章逐章查询；
        // get_many 返回与 ids 对齐的结果，保证导出顺序。
        let documents = DocumentRepository::new(self.pool)
            .get_many(&ids)
            .await?
            .into_iter()
            .map(|document| document.ok_or_else(|| export_error("导出的章节不存在或已被删除")))
            .collect::<Result<Vec<_>, _>>()?;

        let has_volumes = input.include_chapter_titles
            && documents.iter().any(|document| {
                document.folder_id.as_ref().is_some_and(|id| {
                    input
                        .volume_titles
                        .get(id)
                        .is_some_and(|title| !title.trim().is_empty())
                })
            });
        // 有卷时卷标题占 Heading 1，章节标题降为 Heading 2，正文标题继续顺延。
        let chapter_level = if has_volumes {
            2
        } else {
            input.heading_offset.clamp(1, 5)
        };

        let mut blocks: Vec<Block> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();
        let mut current_volume: Option<String> = None;

        for (index, document) in documents.iter().enumerate() {
            if index > 0 && input.page_break_between {
                blocks.push(Block::PageBreak);
            }

            if input.include_chapter_titles {
                let volume_id = document.folder_id.as_deref();
                let volume_title = volume_id
                    .and_then(|id| input.volume_titles.get(id))
                    .map(|title| title.trim())
                    .filter(|title| !title.is_empty());

                if has_volumes {
                    match (volume_id, volume_title) {
                        (Some(id), Some(title)) => {
                            if current_volume.as_deref() != Some(id) {
                                blocks.push(Block::Heading {
                                    level: 1,
                                    inlines: vec![Inline::text(truncate_chars(
                                        title,
                                        MAX_VOLUME_TITLE_CHARS,
                                    ))],
                                });
                                current_volume = Some(id.to_string());
                            }
                        }
                        _ => current_volume = None,
                    }
                }

                blocks.push(Block::Heading {
                    level: chapter_level,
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

            let parsed = tiptap::parse_document(&content, chapter_level);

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

        let rendered = if input.cover_page || input.include_toc || input.page_numbers {
            docx::render_with_options(
                &render_document,
                self.storage,
                docx::DocxOptions {
                    cover_page: input.cover_page,
                    include_toc: input.include_toc,
                    page_numbers: input.page_numbers,
                    header_title: input.header_title,
                    margin_twips: input.margin_twips,
                    body_size_half_points: input.body_size_half_points,
                    line_spacing: input.line_spacing,
                },
            )?
        } else {
            docx::render(&render_document, self.storage)?
        };

        for warning in rendered.warnings {
            warnings.push(warning);
        }

        let warnings = deduplicate(warnings);

        write_atomic(&target, &rendered.bytes)?;

        Ok(ExportDocxResult {
            path: target.to_string_lossy().into_owned(),
            bytes: rendered.bytes.len() as u64,
            chapters: documents.len(),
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

fn truncate_chars(value: &str, max: usize) -> String {
    if value.chars().count() > max {
        value.chars().take(max).collect()
    } else {
        value.to_string()
    }
}

/// 先写同目录临时文件，再替换目标文件，避免失败时留下半截 DOCX。
fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), AppError> {
    let temp = target.with_extension(format!("docx.tmp-{}", uuid::Uuid::new_v4()));

    if let Err(error) = std::fs::write(&temp, bytes) {
        let _ = std::fs::remove_file(&temp);
        return Err(write_error(error));
    }

    if let Err(error) = std::fs::rename(&temp, target) {
        // Windows 上目标已存在时 rename 会失败；先移除旧文件再重试。
        // 移除失败（例如文件被 Word 占用）时保留旧文件，直接返回错误。
        if !target.exists() {
            let _ = std::fs::remove_file(&temp);
            return Err(write_error(error));
        }

        if let Err(remove_error) = std::fs::remove_file(target) {
            let _ = std::fs::remove_file(&temp);
            return Err(write_error(remove_error));
        }

        if let Err(retry_error) = std::fs::rename(&temp, target) {
            let _ = std::fs::remove_file(&temp);
            return Err(write_error(retry_error));
        }
    }

    Ok(())
}

fn write_error(error: std::io::Error) -> AppError {
    let message = match error.kind() {
        std::io::ErrorKind::PermissionDenied => {
            "没有写入权限，或目标文件正被其他程序占用".to_string()
        }
        std::io::ErrorKind::NotFound => "导出目录不存在".to_string(),
        _ if is_disk_full(&error) => "磁盘空间不足，无法写入 DOCX".to_string(),
        _ => format!("写入 DOCX 文件失败：{error}"),
    };

    export_error(message)
}

fn is_disk_full(error: &std::io::Error) -> bool {
    #[cfg(windows)]
    {
        matches!(error.raw_os_error(), Some(39) | Some(112))
    }
    #[cfg(not(windows))]
    {
        error.raw_os_error() == Some(28)
    }
}

fn export_error(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_EXPORT_FAILED", message)
}

#[cfg(test)]
#[path = "document_export_tests.rs"]
mod tests;
