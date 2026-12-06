use sqlx::SqlitePool;

use crate::domain::tag::TagUsage;
use crate::error::AppError;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;

pub struct TagService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> TagService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self) -> Result<Vec<TagUsage>, AppError> {
        TagRepository::new(self.pool).list_usage().await
    }
}
