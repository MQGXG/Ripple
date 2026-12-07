use serde::{Deserialize, Serialize};

use crate::domain::bookmark::Bookmark;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkDto {
    pub id: String,
    pub book_id: String,
    pub locator_json: String,
    pub label: Option<String>,
    pub created_at: String,
}

impl From<Bookmark> for BookmarkDto {
    fn from(bookmark: Bookmark) -> Self {
        Self {
            id: bookmark.id,
            book_id: bookmark.book_id,
            locator_json: bookmark.locator_json,
            label: bookmark.label,
            created_at: bookmark.created_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBookmarkInputDto {
    pub book_id: String,
    pub locator_json: String,
    pub label: Option<String>,
}
