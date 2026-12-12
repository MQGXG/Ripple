use sqlx::SqlitePool;

use crate::error::AppError;
use crate::infrastructure::database::repositories::search_repository::SearchRepository;

pub use crate::domain::search::SearchResult;

const MAX_QUERY_CHARS: usize = 100;
const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 50;

pub struct SearchInput {
    pub query: String,
    pub limit: Option<u32>,
    pub work_id: Option<String>,
}

pub struct SearchService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> SearchService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn search(&self, input: SearchInput) -> Result<Vec<SearchResult>, AppError> {
        let query = input.query.trim().to_string();

        if query.is_empty() {
            return Ok(Vec::new());
        }

        if query.chars().count() > MAX_QUERY_CHARS {
            return Err(AppError::business(
                "SEARCH_INVALID_INPUT",
                format!("搜索词不能超过 {MAX_QUERY_CHARS} 个字符"),
            ));
        }

        let limit = i64::from(input.limit.unwrap_or(DEFAULT_LIMIT as u32)).clamp(1, MAX_LIMIT);
        let repository = SearchRepository::new(self.pool);

        if let Some(work_id) = input
            .work_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            return repository.search_work(work_id, &query, limit).await;
        }

        if query.chars().count() >= 3 {
            let results = repository.search_fts(&query, limit).await?;

            if !results.is_empty() {
                return Ok(results);
            }
        }

        repository.search_like(&query, limit).await
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
