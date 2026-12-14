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

/// 回收站中的书籍摘要。
///
/// 只用于回收站列表，不含阅读进度等普通书库字段；
/// `file_size` 是该书籍所有托管文件占用之和。
#[derive(Debug, Clone)]
pub struct DeletedBook {
    pub id: String,
    pub title: String,
    pub authors_json: String,
    pub cover_path: Option<String>,
    pub source_format: String,
    pub deleted_at: String,
    pub file_size: i64,
}
