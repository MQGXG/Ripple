use serde::{Deserialize, Serialize};

use crate::domain::citation::{CitedExcerpt, CitedNote};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CitedExcerptDto {
    pub id: String,
    pub book_id: Option<String>,
    pub locator_json: Option<String>,
    pub content: String,
    pub book_title: Option<String>,
    pub book_format: Option<String>,
}

impl From<CitedExcerpt> for CitedExcerptDto {
    fn from(excerpt: CitedExcerpt) -> Self {
        Self {
            id: excerpt.id,
            book_id: excerpt.book_id,
            locator_json: excerpt.locator_json,
            content: excerpt.content,
            book_title: excerpt.book_title,
            book_format: excerpt.book_format,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CitedNoteDto {
    pub id: String,
    pub title: Option<String>,
}

impl From<CitedNote> for CitedNoteDto {
    fn from(note: CitedNote) -> Self {
        Self {
            id: note.id,
            title: note.title,
        }
    }
}
