use serde::Serialize;

use crate::domain::book::Book;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookSummaryDto {
    pub id: String,
    pub title: String,
    pub format: String,
    pub updated_at: String,
    pub is_favorite: bool,
}

impl From<Book> for BookSummaryDto {
    fn from(book: Book) -> Self {
        Self {
            id: book.id,
            title: book.title,
            format: book.source_format,
            updated_at: book.updated_at,
            is_favorite: book.is_favorite,
        }
    }
}
