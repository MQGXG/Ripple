use serde::{Deserialize, Serialize};

use crate::domain::note::Note;
use crate::dto::citation::CitedExcerptDto;
use crate::dto::tag::TagDto;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteDto {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
    pub tags: Vec<TagDto>,
    pub citations: Vec<CitedExcerptDto>,
}

impl From<Note> for NoteDto {
    fn from(note: Note) -> Self {
        Self {
            id: note.id,
            title: note.title,
            content: note.content,
            created_at: note.created_at,
            updated_at: note.updated_at,
            tags: note.tags.into_iter().map(TagDto::from).collect(),
            citations: note
                .citations
                .into_iter()
                .map(CitedExcerptDto::from)
                .collect(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNoteInputDto {
    pub title: Option<String>,
    pub content: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub citation_excerpt_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateNoteInputDto {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub citation_excerpt_ids: Vec<String>,
}
