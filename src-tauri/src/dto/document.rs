use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use crate::application::document_history::{CleanupResult, HistoryStats};
use crate::application::document_snapshots::DocumentSnapshotResult;
use crate::domain::document::{
    count_words, Document, DocumentAsset, DocumentFolderSummary, DocumentSummary, DocumentTreeItem,
    DocumentVersion, DocumentVersionSummary, OutlineDocument, RecentDocument,
};
use crate::error::AppError;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentFolderDto {
    pub id: String,
    pub work_id: Option<String>,
    pub parent_id: Option<String>,
    pub name: String,
    pub sort_order: i64,
    pub document_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl From<DocumentFolderSummary> for DocumentFolderDto {
    fn from(summary: DocumentFolderSummary) -> Self {
        Self {
            id: summary.folder.id,
            work_id: summary.folder.work_id,
            parent_id: summary.folder.parent_id,
            name: summary.folder.name,
            sort_order: summary.folder.sort_order,
            document_count: summary.document_count,
            created_at: summary.folder.created_at,
            updated_at: summary.folder.updated_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentSummaryDto {
    pub id: String,
    pub work_id: Option<String>,
    pub folder_id: Option<String>,
    pub title: String,
    pub word_count: i64,
    pub revision: i64,
    pub sort_order: i64,
    pub preview: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentDocumentDto {
    pub id: String,
    pub work_id: String,
    pub work_title: String,
    pub title: String,
    pub preview: String,
    pub word_count: i64,
    pub updated_at: String,
}

impl From<RecentDocument> for RecentDocumentDto {
    fn from(document: RecentDocument) -> Self {
        Self {
            id: document.id,
            work_id: document.work_id,
            work_title: document.work_title,
            title: document.title,
            preview: document.preview,
            word_count: document.word_count,
            updated_at: document.updated_at,
        }
    }
}

impl From<DocumentSummary> for DocumentSummaryDto {
    fn from(summary: DocumentSummary) -> Self {
        Self {
            id: summary.id,
            work_id: summary.work_id,
            folder_id: summary.folder_id,
            title: summary.title,
            word_count: summary.word_count,
            revision: summary.revision,
            sort_order: summary.sort_order,
            preview: summary.preview,
            created_at: summary.created_at,
            updated_at: summary.updated_at,
            deleted_at: summary.deleted_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentTreeItemDto {
    pub id: String,
    pub work_id: String,
    pub folder_id: Option<String>,
    pub title: String,
    pub sort_order: i64,
    pub word_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl From<DocumentTreeItem> for DocumentTreeItemDto {
    fn from(item: DocumentTreeItem) -> Self {
        Self {
            id: item.id,
            work_id: item.work_id,
            folder_id: item.folder_id,
            title: item.title,
            sort_order: item.sort_order,
            word_count: item.word_count,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}

/// 大纲列表项：`category` 为 work / volume / chapter / idea / character / other。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutlineDocumentDto {
    pub id: String,
    pub work_id: String,
    pub title: String,
    pub category: String,
    pub word_count: i64,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl From<OutlineDocument> for OutlineDocumentDto {
    fn from(item: OutlineDocument) -> Self {
        Self {
            id: item.id,
            work_id: item.work_id,
            title: item.title,
            category: item.category,
            word_count: item.word_count,
            sort_order: item.sort_order,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentDetailDto {
    pub id: String,
    pub work_id: Option<String>,
    pub folder_id: Option<String>,
    pub title: String,
    pub content_json: Value,
    pub content_text: String,
    pub word_count: i64,
    pub revision: i64,
    pub sort_order: i64,
    pub preview: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl TryFrom<Document> for DocumentDetailDto {
    type Error = AppError;

    fn try_from(document: Document) -> Result<Self, Self::Error> {
        let content_json = serde_json::from_str(&document.content_json).map_err(|_| {
            AppError::business("DOCUMENT_INVALID_INPUT", "文档内容已损坏，无法读取")
        })?;
        let preview = document.content_text.chars().take(200).collect();

        Ok(Self {
            id: document.id,
            work_id: document.work_id,
            folder_id: document.folder_id,
            title: document.title,
            content_json,
            content_text: document.content_text,
            word_count: document.word_count,
            revision: document.revision,
            sort_order: document.sort_order,
            preview,
            created_at: document.created_at,
            updated_at: document.updated_at,
            deleted_at: document.deleted_at,
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentVersionSummaryDto {
    pub id: String,
    pub document_id: String,
    pub version_number: i64,
    pub is_auto: bool,
    pub change_summary: Option<String>,
    pub preview: String,
    pub created_at: String,
}

impl From<DocumentVersionSummary> for DocumentVersionSummaryDto {
    fn from(summary: DocumentVersionSummary) -> Self {
        Self {
            id: summary.id,
            document_id: summary.document_id,
            version_number: summary.version_number,
            is_auto: summary.is_auto,
            change_summary: summary.change_summary,
            preview: summary.preview,
            created_at: summary.created_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentVersionDetailDto {
    pub id: String,
    pub document_id: String,
    pub version_number: i64,
    pub is_auto: bool,
    pub change_summary: Option<String>,
    pub content_json: Value,
    pub content_text: String,
    pub word_count: i64,
    pub created_at: String,
}

impl TryFrom<DocumentVersion> for DocumentVersionDetailDto {
    type Error = AppError;

    fn try_from(version: DocumentVersion) -> Result<Self, Self::Error> {
        let content_json = serde_json::from_str(&version.content_json).map_err(|_| {
            AppError::business("DOCUMENT_INVALID_INPUT", "版本内容已损坏，无法读取")
        })?;
        let word_count = count_words(&version.content_text);

        Ok(Self {
            id: version.id,
            document_id: version.document_id,
            version_number: version.version_number,
            is_auto: version.change_summary.is_none(),
            change_summary: version.change_summary,
            content_json,
            content_text: version.content_text,
            word_count,
            created_at: version.created_at,
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentAssetDto {
    pub id: String,
    pub document_id: String,
    pub relative_path: String,
    pub mime_type: Option<String>,
    pub created_at: String,
}

impl From<DocumentAsset> for DocumentAssetDto {
    fn from(asset: DocumentAsset) -> Self {
        Self {
            id: asset.id,
            document_id: asset.document_id,
            relative_path: asset.relative_path,
            mime_type: asset.mime_type,
            created_at: asset.created_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentFolderDeleteDto {
    pub moved_documents: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkdownFileDto {
    pub filename: String,
    pub text: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkdownExportResultDto {
    pub path: String,
    pub bytes: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkdownFolderFileInputDto {
    pub filename: String,
    pub markdown: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMarkdownFolderInputDto {
    pub directory: String,
    pub folder_name: String,
    pub files: Vec<MarkdownFolderFileInputDto>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkdownFolderExportResultDto {
    pub directory: String,
    pub files: usize,
    pub bytes: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListDocumentFoldersInputDto {
    /// 作品 ID；省略表示返回全部（兼容旧数据）。
    #[serde(default)]
    pub work_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocumentFolderInputDto {
    #[serde(default)]
    pub work_id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub parent_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameDocumentFolderInputDto {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListDocumentsInputDto {
    /// 作品 ID；省略表示不按作品过滤（兼容旧数据与内部调用）。
    #[serde(default)]
    pub work_id: Option<String>,
    /// 省略表示全部；`null` 表示未分组；字符串表示指定文件夹。
    #[serde(default)]
    pub folder_id: Option<Option<String>>,
    #[serde(default)]
    pub status: Option<String>,
    /// `chapter` 只看章节，`outline` 只看大纲；省略时活动列表为章节、回收站为全部。
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub query: Option<String>,
    #[serde(default)]
    pub limit: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListDocumentTreeInputDto {
    pub work_id: String,
    #[serde(default)]
    pub query: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocumentInputDto {
    #[serde(default)]
    pub work_id: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub folder_id: Option<String>,
    #[serde(default)]
    pub content_json: Option<Value>,
    /// 大纲分类：work / volume / chapter / idea / other；缺省为普通章节。
    #[serde(default)]
    pub outline_kind: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentWordTotalInputDto {
    pub work_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDocumentInputDto {
    pub id: String,
    pub base_revision: i64,
    pub content_json: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameDocumentInputDto {
    pub id: String,
    pub title: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveDocumentInputDto {
    pub id: String,
    #[serde(default)]
    pub folder_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReorderDocumentsInputDto {
    pub work_id: String,
    pub ordered_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocumentVersionInputDto {
    pub id: String,
    pub base_revision: i64,
    #[serde(default)]
    pub change_summary: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreDocumentVersionInputDto {
    pub id: String,
    pub version_id: String,
    pub base_revision: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetDocumentVersionInputDto {
    pub document_id: String,
    pub version_id: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentHistoryStatsDto {
    pub total_count: i64,
    pub total_bytes: i64,
    pub auto_count: i64,
    pub manual_count: i64,
    pub document_count: i64,
    pub document_bytes: i64,
    pub document_auto_count: i64,
    pub document_manual_count: i64,
    pub oldest_at: Option<String>,
    pub newest_at: Option<String>,
}

impl From<HistoryStats> for DocumentHistoryStatsDto {
    fn from(stats: HistoryStats) -> Self {
        Self {
            total_count: stats.total_count,
            total_bytes: stats.total_bytes,
            auto_count: stats.auto_count,
            manual_count: stats.manual_count,
            document_count: stats.document_count,
            document_bytes: stats.document_bytes,
            document_auto_count: stats.document_auto_count,
            document_manual_count: stats.document_manual_count,
            oldest_at: stats.oldest_at,
            newest_at: stats.newest_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentHistoryStatsInputDto {
    pub document_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentHistoryCleanupInputDto {
    pub scope: String,
    pub document_id: Option<String>,
    pub older_than_days: Option<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentHistoryCleanupResultDto {
    pub removed: u64,
    pub freed_bytes: i64,
}

impl From<CleanupResult> for DocumentHistoryCleanupResultDto {
    fn from(result: CleanupResult) -> Self {
        Self {
            removed: result.removed,
            freed_bytes: result.freed_bytes,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadDocumentAssetInputDto {
    pub document_id: String,
    pub source_path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMarkdownInputDto {
    pub path: String,
    pub markdown: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportTextInputDto {
    pub path: String,
    pub text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDocxInputDto {
    pub path: String,
    pub document_ids: Vec<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub volume_titles: HashMap<String, String>,
    #[serde(default = "default_true")]
    pub include_chapter_titles: bool,
    #[serde(default = "default_heading_offset")]
    pub heading_offset: u8,
    #[serde(default = "default_true")]
    pub page_break_between: bool,
    #[serde(default)]
    pub cover_page: bool,
    #[serde(default)]
    pub include_toc: bool,
    #[serde(default)]
    pub page_numbers: bool,
    #[serde(default)]
    pub header_title: bool,
    #[serde(default = "default_margin_twips")]
    pub margin_twips: u32,
    #[serde(default = "default_body_size")]
    pub body_size_half_points: u32,
    #[serde(default = "default_line_spacing")]
    pub line_spacing: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocxExportResultDto {
    pub path: String,
    pub bytes: u64,
    pub chapters: usize,
    pub warnings: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportEpubInputDto {
    pub path: String,
    pub document_ids: Vec<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub volume_titles: HashMap<String, String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EpubExportResultDto {
    pub path: String,
    pub bytes: u64,
    pub chapters: usize,
    pub warnings: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn default_heading_offset() -> u8 {
    1
}

fn default_margin_twips() -> u32 {
    1_440
}

fn default_body_size() -> u32 {
    21
}

fn default_line_spacing() -> u32 {
    360
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentSnapshotInputDto {
    pub id: String,
    #[serde(default)]
    pub force: bool,
    #[serde(default = "default_snapshot_interval")]
    pub min_interval_seconds: u64,
    #[serde(default = "default_snapshot_retention")]
    pub retention: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentSnapshotResultDto {
    pub skipped: bool,
    pub directory: Option<String>,
    pub txt_path: Option<String>,
    pub json_path: Option<String>,
}

impl From<DocumentSnapshotResult> for DocumentSnapshotResultDto {
    fn from(result: DocumentSnapshotResult) -> Self {
        Self {
            skipped: result.skipped,
            directory: result.directory,
            txt_path: result.txt_path,
            json_path: result.json_path,
        }
    }
}

fn default_snapshot_interval() -> u64 {
    600
}

fn default_snapshot_retention() -> u32 {
    20
}
