use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::writer_work::{WriterWorkGroup, WriterWorkSummary};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterWorkDto {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub cover_path: Option<String>,
    pub group_id: Option<String>,
    pub sort_order: i64,
    pub hidden_at: Option<String>,
    pub volume_count: i64,
    pub chapter_count: i64,
    pub word_count: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl From<WriterWorkSummary> for WriterWorkDto {
    fn from(summary: WriterWorkSummary) -> Self {
        Self {
            id: summary.work.id,
            title: summary.work.title,
            author: summary.work.author,
            description: summary.work.description,
            cover_path: summary.work.cover_path,
            group_id: summary.work.group_id,
            sort_order: summary.work.sort_order,
            hidden_at: summary.work.hidden_at,
            volume_count: summary.volume_count,
            chapter_count: summary.chapter_count,
            word_count: summary.word_count,
            created_at: summary.work.created_at,
            updated_at: summary.work.updated_at,
            deleted_at: summary.work.deleted_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListWriterWorksInputDto {
    #[serde(default)]
    pub include_deleted: Option<bool>,
    #[serde(default)]
    pub include_hidden: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateWriterWorkInputDto {
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWriterWorkInputDto {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetWriterWorkCoverInputDto {
    pub id: String,
    pub source_path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetWriterWorkHiddenInputDto {
    pub id: String,
    pub hidden: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveWriterWorkGroupInputDto {
    pub id: String,
    #[serde(default)]
    pub group_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterWorkGroupDto {
    pub id: String,
    pub name: String,
    pub sort_order: i64,
    pub hidden_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<WriterWorkGroup> for WriterWorkGroupDto {
    fn from(group: WriterWorkGroup) -> Self {
        Self {
            id: group.id,
            name: group.name,
            sort_order: group.sort_order,
            hidden_at: group.hidden_at,
            created_at: group.created_at,
            updated_at: group.updated_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListWriterWorkGroupsInputDto {
    #[serde(default)]
    pub include_hidden: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateWriterWorkGroupInputDto {
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameWriterWorkGroupInputDto {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetWriterWorkGroupHiddenInputDto {
    pub id: String,
    pub hidden: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReorderWriterDeskItemDto {
    pub kind: String,
    pub id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReorderWriterDeskInputDto {
    pub items: Vec<ReorderWriterDeskItemDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrepareWriterImportInputDto {
    pub path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeginWriterImportInputDto {
    pub path: String,
    #[serde(default)]
    pub work_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadWriterImportBatchInputDto {
    pub session_id: String,
    #[serde(default)]
    pub offset: usize,
    #[serde(default = "default_import_batch_limit")]
    pub limit: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelWriterImportInputDto {
    pub session_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageWriterImportBatchInputDto {
    pub session_id: String,
    pub chapters: Vec<WriterImportCommitChapterDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinishWriterImportInputDto {
    pub session_id: String,
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

fn default_import_batch_limit() -> usize {
    50
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportChapterPreviewDto {
    pub title: String,
    pub text: String,
    pub volume_title: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportPreviewDto {
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub format: String,
    pub chapters: Vec<WriterImportChapterPreviewDto>,
    pub warnings: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportCommitChapterDto {
    pub title: String,
    pub content_json: Value,
    #[serde(default)]
    pub volume_title: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitWriterImportInputDto {
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    pub chapters: Vec<WriterImportCommitChapterDto>,
    #[serde(default)]
    pub source_path: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportResultDto {
    pub work_id: String,
    pub title: String,
    pub chapters: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppendWriterImportInputDto {
    pub work_id: String,
    pub chapters: Vec<WriterImportCommitChapterDto>,
    #[serde(default)]
    pub source_path: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportAppendResultDto {
    pub work_id: String,
    pub chapters: usize,
    pub document_ids: Vec<String>,
}
