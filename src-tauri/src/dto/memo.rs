use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::application::memo_files::MemoFileImport;
use crate::domain::memo::{Memo, MemoListPage, MemoSummary};
use crate::error::AppError;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoListDto {
    pub items: Vec<MemoSummaryDto>,
    pub total: i64,
}

impl From<MemoListPage> for MemoListDto {
    fn from(page: MemoListPage) -> Self {
        Self {
            items: page.items.into_iter().map(MemoSummaryDto::from).collect(),
            total: page.total,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoSummaryDto {
    pub id: String,
    pub title: String,
    pub preview: String,
    pub word_count: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl From<MemoSummary> for MemoSummaryDto {
    fn from(summary: MemoSummary) -> Self {
        Self {
            id: summary.id,
            title: summary.title,
            preview: summary.preview,
            word_count: summary.word_count,
            revision: summary.revision,
            created_at: summary.created_at,
            updated_at: summary.updated_at,
            deleted_at: summary.deleted_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoDetailDto {
    pub id: String,
    pub title: String,
    pub content_json: Value,
    pub content_text: String,
    pub preview: String,
    pub word_count: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl TryFrom<Memo> for MemoDetailDto {
    type Error = AppError;

    fn try_from(memo: Memo) -> Result<Self, Self::Error> {
        let content_json = serde_json::from_str(&memo.content_json)
            .map_err(|_| AppError::business("MEMO_INVALID_INPUT", "备忘录内容已损坏，无法读取"))?;
        let preview = memo.content_text.chars().take(120).collect();

        Ok(Self {
            id: memo.id,
            title: memo.title,
            content_json,
            content_text: memo.content_text,
            preview,
            word_count: memo.word_count,
            revision: memo.revision,
            created_at: memo.created_at,
            updated_at: memo.updated_at,
            deleted_at: memo.deleted_at,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListMemosInputDto {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub query: Option<String>,
    #[serde(default)]
    pub limit: Option<u32>,
    #[serde(default)]
    pub offset: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMemoInputDto {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub content_json: Option<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemoInputDto {
    pub id: String,
    pub base_revision: i64,
    pub content_json: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameMemoInputDto {
    pub id: String,
    pub title: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseMemoFileInputDto {
    pub path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoFileImportDto {
    pub title: String,
    pub markdown: String,
    pub warnings: Vec<String>,
}

impl From<MemoFileImport> for MemoFileImportDto {
    fn from(value: MemoFileImport) -> Self {
        Self {
            title: value.title,
            markdown: value.markdown,
            warnings: value.warnings,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMemoDocxInputDto {
    pub id: String,
    pub path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoDocxExportDto {
    pub path: String,
    pub bytes: u64,
    pub warnings: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMemoEpubInputDto {
    pub id: String,
    pub path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoEpubExportDto {
    pub path: String,
    pub bytes: u64,
    pub warnings: Vec<String>,
}
