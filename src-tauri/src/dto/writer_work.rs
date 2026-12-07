use serde::{Deserialize, Serialize};

use crate::domain::writer_work::WriterWorkSummary;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterWorkDto {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub cover_path: Option<String>,
    pub sort_order: i64,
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
            sort_order: summary.work.sort_order,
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
