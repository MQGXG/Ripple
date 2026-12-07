use serde::{Deserialize, Serialize};

use crate::domain::reader_note::ReaderNote;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderNoteDto {
    pub id: String,
    pub book_id: String,
    pub locator_json: String,
    pub quote: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<ReaderNote> for ReaderNoteDto {
    fn from(note: ReaderNote) -> Self {
        Self {
            id: note.id,
            book_id: note.book_id,
            locator_json: note.locator_json,
            quote: note.quote,
            content: note.content,
            created_at: note.created_at,
            updated_at: note.updated_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReaderNoteInputDto {
    pub book_id: String,
    pub locator_json: String,
    pub quote: String,
    pub content: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReaderNoteInputDto {
    pub id: String,
    pub content: String,
}
