pub mod chapter;
pub mod file;
pub mod group;

pub use chapter::BookChapter;
pub use file::BookFile;
pub use group::{BookGroup, BookGroupSummary};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub authors_json: String,
    pub publisher: Option<String>,
    pub published_at: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub cover_path: Option<String>,
    pub source_format: String,
    pub is_favorite: bool,
    pub group_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct BookListEntry {
    pub book: Book,
    pub progress_percent: f64,
    pub last_read_at: Option<String>,
    pub file_size: i64,
}
