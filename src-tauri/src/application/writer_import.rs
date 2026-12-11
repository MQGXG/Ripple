use chrono::Utc;
use serde_json::Value;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::domain::document::{
    count_words, document_text, Document, DocumentFolder, DocumentVersion,
};
use crate::domain::writer_work::WriterWork;
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_asset_repository::DocumentAssetRepository;
use crate::infrastructure::database::repositories::document_folder_repository::DocumentFolderRepository;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::database::repositories::document_version_repository::DocumentVersionRepository;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::parsers::docx::parse_docx;
use crate::infrastructure::parsers::parse_epub_content;
use crate::infrastructure::parsers::txt::{is_heading, parse_text};

use super::writer_import_images::{
    cleanup_created_files, contains_image_placeholder, load_images, replace_images,
};
use super::writer_import_staging::PreparedChapter;

const MAX_IMPORT_CHAPTERS: usize = 5_000;
const MAX_WORK_CHAPTERS: i64 = 10_000;
const MAX_WORK_TITLE_CHARS: usize = 40;
const MAX_AUTHOR_CHARS: usize = 40;
const MAX_DESCRIPTION_CHARS: usize = 600;
const MAX_CHAPTER_TITLE_CHARS: usize = 200;
const MAX_JSON_BYTES: usize = 10 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 2_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportTextFormat {
    Plain,
    Markdown,
}

impl ImportTextFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Markdown => "markdown",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WriterImportChapterPreview {
    pub title: String,
    pub text: String,
    pub volume_title: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WriterImportPreview {
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub format: ImportTextFormat,
    pub chapters: Vec<WriterImportChapterPreview>,
    pub warnings: Vec<String>,
}

pub struct WriterImportCommitChapter {
    pub title: String,
    pub content_json: Value,
    pub volume_title: Option<String>,
}

pub struct WriterImportCommitInput {
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub chapters: Vec<WriterImportCommitChapter>,
    pub source_path: Option<String>,
}

pub struct WriterImportAppendInput {
    pub work_id: String,
    pub chapters: Vec<WriterImportCommitChapter>,
    pub source_path: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WriterImportAppendResult {
    pub work_id: String,
    pub chapters: usize,
    pub document_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct WriterImportResult {
    pub work_id: String,
    pub title: String,
    pub chapters: usize,
}

pub struct WriterImportService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> WriterImportService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    /// 解析 TXT / Markdown / EPUB，返回章节预览与文本，由前端转换成 TipTap 后再 commit。
    pub fn prepare(&self, path: &str) -> Result<WriterImportPreview, AppError> {
        let target = validate_import_path(path)?;

        if extension_of(&target) == "epub" {
            return Self::prepare_epub(&target);
        }

        if extension_of(&target) == "docx" {
            return Self::prepare_docx(&target);
        }

        let parsed = parse_text(&target)?;
        let format = if extension_of(&target) == "md" {
            ImportTextFormat::Markdown
        } else {
            ImportTextFormat::Plain
        };

        let chapters = if format == ImportTextFormat::Markdown {
            split_markdown(&parsed.text)
        } else {
            split_plain_text(&parsed.text, &parsed.chapters)
        };

        if chapters.is_empty() {
            return Err(import_error("文件没有可导入的正文"));
        }

        let mut warnings = Vec::new();

        if chapters.len() > MAX_IMPORT_CHAPTERS {
            warnings.push(format!(
                "章节数超过 {MAX_IMPORT_CHAPTERS}，仅导入前 {MAX_IMPORT_CHAPTERS} 章。"
            ));
        }

        Ok(WriterImportPreview {
            title: parsed.title,
            author: if parsed.authors.is_empty() {
                None
            } else {
                Some(parsed.authors.join("、"))
            },
            description: parsed.description,
            format,
            chapters: chapters
                .into_iter()
                .take(MAX_IMPORT_CHAPTERS)
                .map(|(title, text)| WriterImportChapterPreview {
                    title,
                    text,
                    volume_title: None,
                })
                .collect(),
            warnings,
        })
    }

    /// 解析 EPUB 正文；图片和复杂样式由解析层降级为 warning。
    fn prepare_epub(path: &Path) -> Result<WriterImportPreview, AppError> {
        let parsed = parse_epub_content(path).map_err(|error| import_error(error.to_string()))?;

        if parsed.chapters.is_empty() {
            return Err(import_error("EPUB 没有可导入的正文"));
        }

        Ok(WriterImportPreview {
            title: parsed.title,
            author: if parsed.authors.is_empty() {
                None
            } else {
                Some(parsed.authors.join("、"))
            },
            description: parsed.description,
            format: ImportTextFormat::Plain,
            chapters: parsed
                .chapters
                .into_iter()
                .take(MAX_IMPORT_CHAPTERS)
                .map(|chapter| WriterImportChapterPreview {
                    title: chapter.title,
                    text: chapter.text,
                    volume_title: None,
                })
                .collect(),
            warnings: parsed.warnings,
        })
    }

    /// 解析 DOCX；正文转成 Markdown 后由前端转 TipTap。
    fn prepare_docx(path: &Path) -> Result<WriterImportPreview, AppError> {
        let parsed = parse_docx(path).map_err(|error| import_error(error.to_string()))?;

        if parsed.chapters.is_empty() {
            return Err(import_error("DOCX 没有可导入的正文"));
        }

        Ok(WriterImportPreview {
            title: parsed.title,
            author: if parsed.authors.is_empty() {
                None
            } else {
                Some(parsed.authors.join("、"))
            },
            description: None,
            format: ImportTextFormat::Markdown,
            chapters: parsed
                .chapters
                .into_iter()
                .take(MAX_IMPORT_CHAPTERS)
                .map(|chapter| WriterImportChapterPreview {
                    title: chapter.title,
                    text: chapter.markdown,
                    volume_title: chapter.volume_title,
                })
                .collect(),
            warnings: parsed.warnings,
        })
    }

    /// 在一个事务内创建作品、章节与初始版本；任一步失败整体回滚。
    fn prepare_chapters(
        &self,
        chapters: Vec<WriterImportCommitChapter>,
        source_path: Option<String>,
    ) -> Result<(Vec<PreparedChapter>, Vec<PathBuf>), AppError> {
        let needs_images = chapters
            .iter()
            .any(|chapter| contains_image_placeholder(&chapter.content_json));
        let images = if needs_images {
            load_images(source_path.as_deref())?
        } else {
            HashMap::new()
        };
        let now = Utc::now().to_rfc3339();
        let mut prepared = Vec::with_capacity(chapters.len());
        let mut created_files = Vec::new();

        let result = (|| -> Result<(), AppError> {
            for (index, chapter) in chapters.into_iter().enumerate() {
                let id = Uuid::new_v4().to_string();
                let title = normalize_chapter_title(chapter.title, index);
                let mut content_value = chapter.content_json;
                let assets = replace_images(
                    &mut content_value,
                    &id,
                    &images,
                    self.storage,
                    &now,
                    &mut created_files,
                )?;
                let (content_json, content_text, word_count) =
                    normalize_chapter_content(content_value)?;

                prepared.push(PreparedChapter {
                    id,
                    title,
                    content_json,
                    content_text,
                    word_count,
                    volume_title: normalize_volume_title(chapter.volume_title),
                    assets,
                });
            }

            Ok(())
        })();

        if let Err(error) = result {
            cleanup_created_files(&created_files);
            return Err(error);
        }

        Ok((prepared, created_files))
    }

    /// 在一个事务内创建作品、章节与初始版本；任一步失败整体回滚。
    #[cfg(test)]
    pub async fn commit(
        &self,
        input: WriterImportCommitInput,
    ) -> Result<WriterImportResult, AppError> {
        self.commit_with_progress(input, None).await
    }

    /// 校验追加目标作品存在且未删除。
    pub async fn ensure_target_work(&self, work_id: &str) -> Result<(), AppError> {
        let work = WriterWorkRepository::new(self.pool)
            .get(work_id)
            .await?
            .ok_or_else(|| AppError::business("WRITER_WORK_NOT_FOUND", "作品不存在或已删除"))?;

        if work.deleted_at.is_some() {
            return Err(AppError::business(
                "WRITER_WORK_NOT_FOUND",
                "作品不存在或已删除",
            ));
        }

        Ok(())
    }

    pub async fn commit_with_progress(
        &self,
        input: WriterImportCommitInput,
        progress: Option<&(dyn Fn(usize, usize) + Sync)>,
    ) -> Result<WriterImportResult, AppError> {
        if input.chapters.is_empty() {
            return Err(import_error("没有可导入的章节"));
        }

        if input.chapters.len() > MAX_IMPORT_CHAPTERS {
            return Err(import_error(format!(
                "章节数不能超过 {MAX_IMPORT_CHAPTERS}"
            )));
        }

        let title = normalize_work_title(&input.title);
        let author = normalize_optional_text(input.author, MAX_AUTHOR_CHARS);
        let description = normalize_optional_text(input.description, MAX_DESCRIPTION_CHARS);
        let (prepared, created_files) = self.prepare_chapters(input.chapters, input.source_path)?;
        let now = Utc::now().to_rfc3339();
        let work_id = Uuid::new_v4().to_string();

        let result = async {
            let mut tx = self.pool.begin().await?;
            let sort_order = WriterWorkRepository::next_sort_order_in(&mut tx).await?;

            let work = WriterWork {
                id: work_id.clone(),
                title: title.clone(),
                author,
                description,
                cover_path: None,
                group_id: None,
                sort_order,
                hidden_at: None,
                created_at: now.clone(),
                updated_at: now.clone(),
                deleted_at: None,
            };

            WriterWorkRepository::create_in(&mut tx, &work).await?;

            let mut folder_ids: HashMap<String, String> = HashMap::new();
            let mut next_folder_order = 0i64;

            for chapter in &prepared {
                let Some(volume) = chapter.volume_title.as_deref() else {
                    continue;
                };
                let key = volume.to_lowercase();

                if folder_ids.contains_key(&key) {
                    continue;
                }

                let folder = DocumentFolder {
                    id: Uuid::new_v4().to_string(),
                    work_id: Some(work_id.clone()),
                    parent_id: None,
                    name: volume.to_string(),
                    sort_order: next_folder_order,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };
                DocumentFolderRepository::create_in(&mut tx, &folder).await?;
                folder_ids.insert(key, folder.id);
                next_folder_order += 1;
            }

            let chapter_count = prepared.len();

            for (index, chapter) in prepared.into_iter().enumerate() {
                let folder_id = chapter
                    .volume_title
                    .as_deref()
                    .and_then(|volume| folder_ids.get(&volume.to_lowercase()))
                    .cloned();
                let document = Document {
                    id: chapter.id,
                    work_id: Some(work_id.clone()),
                    folder_id,
                    title: chapter.title,
                    content_json: chapter.content_json.clone(),
                    content_text: chapter.content_text.clone(),
                    word_count: chapter.word_count,
                    revision: 0,
                    sort_order: index as i64,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                    deleted_at: None,
                };

                DocumentRepository::create_in(&mut tx, &document).await?;

                for asset in chapter.assets {
                    DocumentAssetRepository::create_in(&mut tx, &asset).await?;
                }

                let version = DocumentVersion {
                    id: Uuid::new_v4().to_string(),
                    document_id: document.id,
                    version_number: 1,
                    content_json: chapter.content_json,
                    content_text: chapter.content_text,
                    change_summary: Some("初始版本".to_string()),
                    created_at: now.clone(),
                };

                DocumentVersionRepository::create_in(&mut tx, &version).await?;

                if let Some(progress) = progress {
                    progress(index + 1, chapter_count);
                }
            }

            tx.commit().await?;

            Ok(WriterImportResult {
                work_id,
                title,
                chapters: chapter_count,
            })
        }
        .await;

        if result.is_err() {
            cleanup_created_files(&created_files);
        }

        result
    }

    /// 追加章节到现有作品；排序从当前末尾继续，整体事务提交。
    #[cfg(test)]
    pub async fn append(
        &self,
        input: WriterImportAppendInput,
    ) -> Result<WriterImportAppendResult, AppError> {
        self.append_with_progress(input, None).await
    }

    pub async fn append_with_progress(
        &self,
        input: WriterImportAppendInput,
        progress: Option<&(dyn Fn(usize, usize) + Sync)>,
    ) -> Result<WriterImportAppendResult, AppError> {
        if input.chapters.is_empty() {
            return Err(import_error("没有可追加的章节"));
        }

        if input.chapters.len() > MAX_IMPORT_CHAPTERS {
            return Err(import_error(format!(
                "单次追加章节不能超过 {MAX_IMPORT_CHAPTERS}"
            )));
        }

        let work_id = input.work_id.trim().to_string();

        if work_id.is_empty() {
            return Err(import_error("作品 ID 不能为空"));
        }

        let work = WriterWorkRepository::new(self.pool)
            .get(&work_id)
            .await?
            .ok_or_else(|| AppError::business("WRITER_WORK_NOT_FOUND", "作品不存在或已删除"))?;

        if work.deleted_at.is_some() {
            return Err(AppError::business(
                "WRITER_WORK_NOT_FOUND",
                "作品不存在或已删除",
            ));
        }

        let existing_folders = DocumentFolderRepository::new(self.pool)
            .list(Some(&work_id))
            .await?;
        let mut folder_ids: HashMap<String, String> = HashMap::new();
        let mut next_folder_order = 0i64;

        for summary in existing_folders {
            if summary.folder.parent_id.is_none() {
                folder_ids
                    .entry(summary.folder.name.to_lowercase())
                    .or_insert(summary.folder.id.clone());
                next_folder_order = next_folder_order.max(summary.folder.sort_order + 1);
            }
        }

        let (prepared, created_files) = self.prepare_chapters(input.chapters, input.source_path)?;
        let now = Utc::now().to_rfc3339();
        let chapter_count = prepared.len();

        let result = async {
            let mut tx = self.pool.begin().await?;
            let current_count = DocumentRepository::count_active_in(&mut tx, &work_id).await?;

            if current_count + chapter_count as i64 > MAX_WORK_CHAPTERS {
                return Err(import_error(format!(
                    "作品章节总数不能超过 {MAX_WORK_CHAPTERS}"
                )));
            }

            for chapter in &prepared {
                let Some(volume) = chapter.volume_title.as_deref() else {
                    continue;
                };
                let key = volume.to_lowercase();

                if folder_ids.contains_key(&key) {
                    continue;
                }

                let folder = DocumentFolder {
                    id: Uuid::new_v4().to_string(),
                    work_id: Some(work_id.clone()),
                    parent_id: None,
                    name: volume.to_string(),
                    sort_order: next_folder_order,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };
                DocumentFolderRepository::create_in(&mut tx, &folder).await?;
                folder_ids.insert(key, folder.id);
                next_folder_order += 1;
            }

            let start_order =
                DocumentRepository::next_sort_order_in(&mut tx, Some(&work_id)).await?;
            let mut document_ids = Vec::with_capacity(chapter_count);

            for (index, chapter) in prepared.into_iter().enumerate() {
                let folder_id = chapter
                    .volume_title
                    .as_deref()
                    .and_then(|volume| folder_ids.get(&volume.to_lowercase()))
                    .cloned();
                let document = Document {
                    id: chapter.id,
                    work_id: Some(work_id.clone()),
                    folder_id,
                    title: chapter.title,
                    content_json: chapter.content_json.clone(),
                    content_text: chapter.content_text.clone(),
                    word_count: chapter.word_count,
                    revision: 0,
                    sort_order: start_order + index as i64,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                    deleted_at: None,
                };

                DocumentRepository::create_in(&mut tx, &document).await?;
                document_ids.push(document.id.clone());

                for asset in chapter.assets {
                    DocumentAssetRepository::create_in(&mut tx, &asset).await?;
                }

                let version = DocumentVersion {
                    id: Uuid::new_v4().to_string(),
                    document_id: document.id,
                    version_number: 1,
                    content_json: chapter.content_json,
                    content_text: chapter.content_text,
                    change_summary: Some("初始版本".to_string()),
                    created_at: now.clone(),
                };

                DocumentVersionRepository::create_in(&mut tx, &version).await?;

                if let Some(progress) = progress {
                    progress(index + 1, chapter_count);
                }
            }

            WriterWorkRepository::touch_in(&mut tx, &work_id, &now).await?;
            tx.commit().await?;

            Ok(WriterImportAppendResult {
                work_id,
                chapters: document_ids.len(),
                document_ids,
            })
        }
        .await;

        if result.is_err() {
            cleanup_created_files(&created_files);
        }

        result
    }
}

fn validate_import_path(path: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() {
        return Err(import_error("导入路径为空"));
    }

    let target = Path::new(trimmed);
    let extension = extension_of(target);

    if !matches!(
        extension.as_str(),
        "txt" | "md" | "markdown" | "epub" | "docx"
    ) {
        return Err(import_error("写作导入目前支持 TXT / MD / EPUB / DOCX"));
    }

    Ok(target.to_path_buf())
}

fn extension_of(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// TXT / Markdown 的章节正文：跳过标题行，保留标题到下一章之间的内容。
fn split_plain_text(
    text: &str,
    chapters: &[crate::infrastructure::parsers::txt::ParsedTextChapter],
) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();

    if chapters.is_empty() {
        return vec![("全文".to_string(), text.to_string())];
    }

    chapters
        .iter()
        .enumerate()
        .map(|(index, chapter)| {
            let start = chapter.line_index.min(lines.len());
            let end = chapters
                .get(index + 1)
                .map(|next| next.line_index)
                .unwrap_or(lines.len())
                .min(lines.len());
            let body_start = if chapter.title == "全文" {
                start
            } else {
                (start + 1).min(end)
            };

            (
                chapter.title.clone(),
                lines[body_start..end].join("\n").trim().to_string(),
            )
        })
        .collect()
}

/// Markdown 额外把 `#` / `##` 标题当作章节边界，正文仍保留 Markdown 原文。
fn split_markdown(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut starts = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if trimmed.starts_with("# ") || trimmed.starts_with("## ") || is_heading(trimmed) {
            starts.push(index);
        }
    }

    if starts.is_empty() {
        return vec![("全文".to_string(), text.to_string())];
    }

    starts
        .iter()
        .enumerate()
        .map(|(index, start)| {
            let end = starts
                .get(index + 1)
                .copied()
                .unwrap_or(lines.len())
                .min(lines.len());
            let title = lines[*start]
                .trim()
                .trim_start_matches('#')
                .trim()
                .to_string();
            let body_start = (*start + 1).min(end);

            (
                if title.is_empty() {
                    format!("第 {} 章", index + 1)
                } else {
                    title
                },
                lines[body_start..end].join("\n").trim().to_string(),
            )
        })
        .collect()
}

fn normalize_work_title(value: &str) -> String {
    let title = value.trim();
    let title: String = title.chars().take(MAX_WORK_TITLE_CHARS).collect();

    if title.is_empty() {
        "导入的作品".to_string()
    } else {
        title
    }
}

fn normalize_optional_text(value: Option<String>, max_chars: usize) -> Option<String> {
    let value = value?;
    let value = value.trim();
    let value: String = value.chars().take(max_chars).collect();

    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn normalize_chapter_title(value: String, index: usize) -> String {
    let title = value.trim();
    let title: String = title.chars().take(MAX_CHAPTER_TITLE_CHARS).collect();

    if title.is_empty() {
        format!("第 {} 章", index + 1)
    } else {
        title
    }
}

fn normalize_volume_title(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(100).collect())
}

fn normalize_chapter_content(value: Value) -> Result<(String, String, i64), AppError> {
    value
        .as_object()
        .ok_or_else(|| import_error("章节内容必须是 JSON 对象"))?;

    if value.get("type").and_then(Value::as_str) != Some("doc") {
        return Err(import_error("章节内容根节点必须是 doc"));
    }

    if let Some(content) = value.get("content") {
        if !content.is_array() {
            return Err(import_error("章节内容 content 必须是数组"));
        }
    }

    let content_json =
        serde_json::to_string(&value).map_err(|_| import_error("章节内容不是合法 JSON"))?;

    if content_json.len() > MAX_JSON_BYTES {
        return Err(import_error("单章内容不能超过 10 MB"));
    }

    let content_text = document_text(&value);

    if content_text.chars().count() > MAX_TEXT_CHARS {
        return Err(import_error("单章正文不能超过 200 万字符"));
    }

    let word_count = count_words(&content_text);

    Ok((content_json, content_text, word_count))
}

fn import_error(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_IMPORT_FAILED", message)
}

#[cfg(test)]
#[path = "writer_import_tests.rs"]
mod tests;
