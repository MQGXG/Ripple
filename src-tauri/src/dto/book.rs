use serde::{Deserialize, Serialize};

use crate::domain::book::{Book, BookChapter, BookFile};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookSummaryDto {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub format: String,
    pub updated_at: String,
    pub is_favorite: bool,
}

impl From<Book> for BookSummaryDto {
    fn from(book: Book) -> Self {
        Self {
            id: book.id,
            title: book.title,
            authors: serde_json::from_str(&book.authors_json).unwrap_or_default(),
            format: book.source_format,
            updated_at: book.updated_at,
            is_favorite: book.is_favorite,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookDetailDto {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub authors: Vec<String>,
    pub publisher: Option<String>,
    pub published_at: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub cover_path: Option<String>,
    pub format: String,
    pub is_favorite: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Book> for BookDetailDto {
    fn from(book: Book) -> Self {
        Self {
            id: book.id,
            title: book.title,
            subtitle: book.subtitle,
            authors: serde_json::from_str(&book.authors_json).unwrap_or_default(),
            publisher: book.publisher,
            published_at: book.published_at,
            language: book.language,
            description: book.description,
            cover_path: book.cover_path,
            format: book.source_format,
            is_favorite: book.is_favorite,
            created_at: book.created_at,
            updated_at: book.updated_at,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookImportResultDto {
    pub task_id: String,
    pub book: BookDetailDto,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookChapterDto {
    pub id: String,
    pub book_id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub href: Option<String>,
    pub order_index: i64,
}

impl From<BookChapter> for BookChapterDto {
    fn from(chapter: BookChapter) -> Self {
        Self {
            id: chapter.id,
            book_id: chapter.book_id,
            parent_id: chapter.parent_id,
            title: chapter.title,
            href: chapter.href,
            order_index: chapter.order_index,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookFileDto {
    pub id: String,
    pub book_id: String,
    pub relative_path: String,
    pub original_filename: String,
    pub file_format: String,
    pub mime_type: Option<String>,
    pub file_size: i64,
    pub file_hash: String,
    pub imported_at: String,
}

impl From<BookFile> for BookFileDto {
    fn from(file: BookFile) -> Self {
        Self {
            id: file.id,
            book_id: file.book_id,
            relative_path: file.relative_path,
            original_filename: file.original_filename,
            file_format: file.file_format,
            mime_type: file.mime_type,
            file_size: file.file_size,
            file_hash: file.file_hash,
            imported_at: file.imported_at,
        }
    }
}

/// 书籍元数据编辑入参。字段由 command 层校验后转换为
/// `application::books::BookMetadataUpdate`。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookUpdateInput {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    pub publisher: Option<String>,
    pub published_at: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub cover_path: Option<String>,
    #[serde(default)]
    pub is_favorite: bool,
}
