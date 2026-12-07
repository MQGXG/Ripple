use sqlx::SqlitePool;

use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;

/// 阅读窗口的业务前置校验：窗口创建属于 Tauri 层，书籍存在性属于应用层。
pub struct ReaderWindowService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ReaderWindowService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn ensure_book_exists(&self, book_id: &str) -> Result<(), AppError> {
        if BookRepository::new(self.pool).get(book_id).await?.is_none() {
            return Err(AppError::business(
                "READER_WINDOW_BOOK_NOT_FOUND",
                "书籍不存在或已删除",
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memory database");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations");

        pool
    }

    #[tokio::test]
    async fn rejects_missing_book() {
        let pool = test_pool().await;
        let error = ReaderWindowService::new(&pool)
            .ensure_book_exists("missing")
            .await
            .expect_err("missing book");

        assert_eq!(error.code(), "READER_WINDOW_BOOK_NOT_FOUND");
    }
}
