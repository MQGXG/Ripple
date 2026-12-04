use sqlx::SqlitePool;

use crate::domain::book::Book;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct BookRow {
    id: String,
    title: String,
    subtitle: Option<String>,
    authors_json: String,
    publisher: Option<String>,
    published_at: Option<String>,
    language: Option<String>,
    description: Option<String>,
    cover_path: Option<String>,
    source_format: String,
    is_favorite: bool,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<BookRow> for Book {
    fn from(row: BookRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            subtitle: row.subtitle,
            authors_json: row.authors_json,
            publisher: row.publisher,
            published_at: row.published_at,
            language: row.language,
            description: row.description,
            cover_path: row.cover_path,
            source_format: row.source_format,
            is_favorite: row.is_favorite,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

pub struct BookRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, limit: i64) -> Result<Vec<Book>, AppError> {
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, subtitle, authors_json, publisher, published_at, language,
                    description, cover_path, source_format, is_favorite, created_at, updated_at, deleted_at
             FROM books
             WHERE deleted_at IS NULL
             ORDER BY updated_at DESC
             LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(Book::from).collect())
    }

    pub async fn count(&self) -> Result<i64, AppError> {
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM books WHERE deleted_at IS NULL")
                .fetch_one(self.pool)
                .await?;

        Ok(count)
    }
}
