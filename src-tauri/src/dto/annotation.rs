use serde::{Deserialize, Serialize};

use crate::application::annotations::HighlightWithAnnotations;
use crate::domain::annotation::Annotation;
use crate::domain::highlight::Highlight;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationDto {
    pub id: String,
    pub highlight_id: String,
    pub book_id: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Annotation> for AnnotationDto {
    fn from(annotation: Annotation) -> Self {
        Self {
            id: annotation.id,
            highlight_id: annotation.highlight_id,
            book_id: annotation.book_id,
            content: annotation.content,
            created_at: annotation.created_at,
            updated_at: annotation.updated_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HighlightDto {
    pub id: String,
    pub book_id: String,
    pub locator_json: String,
    pub selected_text: String,
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub annotations: Vec<AnnotationDto>,
}

impl From<Highlight> for HighlightDto {
    fn from(highlight: Highlight) -> Self {
        Self {
            id: highlight.id,
            book_id: highlight.book_id,
            locator_json: highlight.locator_json,
            selected_text: highlight.selected_text,
            color: highlight.color,
            created_at: highlight.created_at,
            updated_at: highlight.updated_at,
            annotations: Vec::new(),
        }
    }
}

impl From<HighlightWithAnnotations> for HighlightDto {
    fn from(value: HighlightWithAnnotations) -> Self {
        let mut dto = HighlightDto::from(value.highlight);
        dto.annotations = value
            .annotations
            .into_iter()
            .map(AnnotationDto::from)
            .collect();
        dto
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateHighlightInputDto {
    pub book_id: String,
    pub locator_json: String,
    pub selected_text: String,
    pub color: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateHighlightInputDto {
    pub book_id: String,
    pub highlight_id: String,
    pub color: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAnnotationInputDto {
    pub book_id: String,
    pub highlight_id: String,
    pub content: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAnnotationInputDto {
    pub book_id: String,
    pub annotation_id: String,
    pub content: String,
}
