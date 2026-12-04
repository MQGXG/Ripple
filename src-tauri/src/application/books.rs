use sqlx::SqlitePool;

use crate::domain::book::Book;
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;

pub struct BookService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, limit: i64) -> Result<Vec<Book>, AppError> {
        BookRepository::new(self.pool).list(limit).await
    }

    pub async fn count(&self) -> Result<i64, AppError> {
        BookRepository::new(self.pool).count().await
    }
}
