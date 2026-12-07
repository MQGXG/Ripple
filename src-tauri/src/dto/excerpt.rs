use serde::{Deserialize, Serialize};

use crate::domain::excerpt::Excerpt;
use crate::dto::citation::CitedNoteDto;
use crate::dto::tag::TagDto;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcerptDto {
    pub id: String,
    pub book_id: Option<String>,
    pub document_id: Option<String>,
    pub chapter_id: Option<String>,
    pub locator_json: Option<String>,
    pub content: String,
    pub note: Option<String>,
    pub book_title: Option<String>,
    pub book_format: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub tags: Vec<TagDto>,
    pub cited_by: Vec<CitedNoteDto>,
}

impl From<Excerpt> for ExcerptDto {
    fn from(excerpt: Excerpt) -> Self {
        Self {
            id: excerpt.id,
            book_id: excerpt.book_id,
            document_id: excerpt.document_id,
            chapter_id: excerpt.chapter_id,
            locator_json: excerpt.locator_json,
            content: excerpt.content,
            note: excerpt.note,
            book_title: excerpt.book_title,
            book_format: excerpt.book_format,
            created_at: excerpt.created_at,
            updated_at: excerpt.updated_at,
            tags: excerpt.tags.into_iter().map(TagDto::from).collect(),
            cited_by: excerpt
                .cited_by
                .into_iter()
                .map(CitedNoteDto::from)
                .collect(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateExcerptInputDto {
    pub book_id: String,
    pub locator_json: String,
    pub content: String,
    pub note: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateExcerptNoteInputDto {
    pub book_id: String,
    pub excerpt_id: String,
    pub note: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetExcerptTagsInputDto {
    pub book_id: String,
    pub excerpt_id: String,
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcerptRefDto {
    pub book_id: String,
    pub excerpt_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportExcerptsInputDto {
    pub format: String,
    pub book_id: Option<String>,
    pub tag_id: Option<String>,
    pub query: Option<String>,
    pub path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchExcerptInputDto {
    pub items: Vec<ExcerptRefDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchAddTagsInputDto {
    pub items: Vec<ExcerptRefDto>,
    pub tags: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportExcerptsResultDto {
    pub count: usize,
    pub path: String,
}
