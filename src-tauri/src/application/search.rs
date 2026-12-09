use serde::Serialize;
use sqlx::{Row, SqlitePool};

use crate::error::AppError;

const MAX_QUERY_CHARS: usize = 100;
const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 50;

pub struct SearchInput {
    pub query: String,
    pub limit: Option<u32>,
    pub work_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub snippet: String,
    pub match_count: Option<i64>,
    pub book_id: Option<String>,
    pub work_id: Option<String>,
    pub document_id: Option<String>,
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

        if let Some(work_id) = input
            .work_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            return self.search_work(work_id, &query, limit).await;
        }

        if query.chars().count() >= 3 {
            let results = self.search_fts(&query, limit).await?;

            if !results.is_empty() {
                return Ok(results);
            }
        }

        self.search_like(&query, limit).await
    }

    async fn search_fts(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let fts_query = format!("\"{}\"", query.replace('"', "\"\""));
        let mut results = Vec::new();

        results.extend(self.fts_books(&fts_query, limit).await?);
        results.extend(self.fts_documents(&fts_query, limit).await?);
        results.extend(self.fts_memos(&fts_query, limit).await?);
        results.extend(self.fts_characters(&fts_query, limit).await?);
        results.extend(self.fts_chapters(&fts_query, limit).await?);
        results.extend(self.fts_excerpts(&fts_query, limit).await?);
        results.extend(self.fts_notes(&fts_query, limit).await?);

        Ok(results)
    }

    async fn fts_books(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT b.id AS id, b.title AS title,
                    COALESCE(NULLIF(snippet(search_books, 3, '', '', '…', 16), ''), b.title) AS snippet,
                    b.id AS book_id, NULL AS work_id, NULL AS document_id
             FROM search_books
             JOIN books b ON b.id = search_books.entity_id
             WHERE search_books MATCH ? AND b.deleted_at IS NULL
             ORDER BY rank
             LIMIT ?",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter().map(|row| row_to_result(row, "book")).collect()
    }

    async fn fts_chapters(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT c.id AS id, c.title AS title, b.title AS snippet,
                    c.book_id AS book_id, NULL AS work_id, NULL AS document_id
             FROM search_chapters
             JOIN book_chapters c ON c.id = search_chapters.entity_id
             JOIN books b ON b.id = c.book_id
             WHERE search_chapters MATCH ? AND b.deleted_at IS NULL
             ORDER BY rank
             LIMIT ?",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "chapter"))
            .collect()
    }

    async fn fts_documents(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT d.id AS id, d.title AS title,
                    COALESCE(NULLIF(snippet(search_documents, 3, '', '', '…', 16), ''), substr(d.content_text, 1, 180)) AS snippet,
                    NULL AS book_id, d.work_id AS work_id, d.id AS document_id
             FROM search_documents
             JOIN documents d ON d.id = search_documents.entity_id
             LEFT JOIN writer_works w ON w.id = d.work_id
             WHERE search_documents MATCH ? AND d.deleted_at IS NULL
               AND (d.work_id IS NULL OR w.deleted_at IS NULL)
             ORDER BY rank
             LIMIT ?",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "document"))
            .collect()
    }

    async fn fts_memos(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT m.id AS id, m.title AS title,
                    COALESCE(NULLIF(snippet(search_memos, 2, '', '', '…', 16), ''), substr(m.content_text, 1, 180)) AS snippet,
                    NULL AS book_id, NULL AS work_id, NULL AS document_id
             FROM search_memos
             JOIN memos m ON m.id = search_memos.entity_id
             WHERE search_memos MATCH ? AND m.deleted_at IS NULL
             ORDER BY rank
             LIMIT ?",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter().map(|row| row_to_result(row, "memo")).collect()
    }

    async fn fts_characters(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT c.id AS id, c.name AS title,
                    COALESCE(NULLIF(snippet(search_characters, 3, '', '', '…', 16), ''), NULLIF(c.aliases_text, ''), substr(c.intro_text, 1, 180), c.name) AS snippet,
                    NULL AS book_id, c.work_id AS work_id, NULL AS document_id
             FROM search_characters
             JOIN writer_characters c ON c.id = search_characters.entity_id
             JOIN writer_works w ON w.id = c.work_id
             WHERE search_characters MATCH ? AND c.deleted_at IS NULL AND w.deleted_at IS NULL
             ORDER BY rank
             LIMIT ?",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "character"))
            .collect()
    }

    async fn fts_excerpts(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT e.id AS id,
                    COALESCE(NULLIF(e.note, ''), substr(e.content, 1, 80)) AS title,
                    snippet(search_excerpts, 3, '', '', '…', 16) AS snippet,
                    e.book_id AS book_id, NULL AS work_id, e.document_id AS document_id
             FROM search_excerpts
             JOIN excerpts e ON e.id = search_excerpts.entity_id
             WHERE search_excerpts MATCH ? AND e.deleted_at IS NULL
             ORDER BY rank
             LIMIT ?",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "excerpt"))
            .collect()
    }

    async fn fts_notes(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT n.id AS id,
                    COALESCE(NULLIF(n.title, ''), substr(n.content_text, 1, 80)) AS title,
                    snippet(search_notes, 2, '', '', '…', 16) AS snippet,
                    NULL AS book_id, NULL AS work_id, NULL AS document_id
             FROM search_notes
             JOIN notes n ON n.id = search_notes.entity_id
             WHERE search_notes MATCH ? AND n.deleted_at IS NULL
             ORDER BY rank
             LIMIT ?",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter().map(|row| row_to_result(row, "note")).collect()
    }

    /// 本书搜索：只查当前作品的写作章节，不返回书籍、摘录或笔记。
    async fn search_work(
        &self,
        work_id: &str,
        query: &str,
        limit: i64,
    ) -> Result<Vec<SearchResult>, AppError> {
        if query.chars().count() >= 3 {
            let fts_query = format!("\"{}\"", query.replace('"', "\"\""));
            let results = self
                .fts_documents_in_work(work_id, query, &fts_query, limit)
                .await?;

            if !results.is_empty() {
                return Ok(results);
            }
        }

        let pattern = like_pattern(query);
        self.like_documents_in_work(work_id, &pattern, query, limit)
            .await
    }

    async fn fts_documents_in_work(
        &self,
        work_id: &str,
        term: &str,
        query: &str,
        limit: i64,
    ) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT d.id AS id, d.title AS title,
                    COALESCE(NULLIF(snippet(search_documents, 3, '', '', '…', 16), ''), substr(d.content_text, 1, 180)) AS snippet,
                    (length(lower(d.content_text)) - length(replace(lower(d.content_text), lower(?), ''))) / length(?) AS match_count,
                    NULL AS book_id, d.work_id AS work_id, d.id AS document_id
             FROM search_documents
             JOIN documents d ON d.id = search_documents.entity_id
             JOIN writer_works w ON w.id = d.work_id
             WHERE search_documents MATCH ? AND d.deleted_at IS NULL
               AND d.work_id = ? AND w.deleted_at IS NULL
             ORDER BY d.sort_order ASC, d.created_at ASC
             LIMIT ?",
        )
        .bind(term)
        .bind(term)
        .bind(query)
        .bind(work_id)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "document"))
            .collect()
    }

    async fn like_documents_in_work(
        &self,
        work_id: &str,
        pattern: &str,
        query: &str,
        limit: i64,
    ) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT d.id AS id, d.title AS title,
                    CASE
                      WHEN instr(lower(d.content_text), lower(?)) > 40
                        THEN substr(d.content_text, instr(lower(d.content_text), lower(?)) - 40, 180)
                      ELSE substr(d.content_text, 1, 180)
                    END AS snippet,
                    (length(lower(d.content_text)) - length(replace(lower(d.content_text), lower(?), ''))) / length(?) AS match_count,
                    NULL AS book_id, d.work_id AS work_id, d.id AS document_id
             FROM documents d
             JOIN writer_works w ON w.id = d.work_id
             WHERE d.deleted_at IS NULL AND d.work_id = ? AND w.deleted_at IS NULL
               AND (d.title LIKE ? ESCAPE '\\' OR d.content_text LIKE ? ESCAPE '\\')
             ORDER BY d.sort_order ASC, d.created_at ASC
             LIMIT ?",
        )
        .bind(query)
        .bind(query)
        .bind(query)
        .bind(query)
        .bind(work_id)
        .bind(pattern)
        .bind(pattern)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "document"))
            .collect()
    }

    async fn search_like(&self, query: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let pattern = like_pattern(query);
        let mut results = Vec::new();

        results.extend(self.like_books(&pattern, query, limit).await?);
        results.extend(self.like_documents(&pattern, query, limit).await?);
        results.extend(self.like_memos(&pattern, limit).await?);
        results.extend(self.like_characters(&pattern, limit).await?);
        results.extend(self.like_chapters(&pattern, limit).await?);
        results.extend(self.like_excerpts(&pattern, limit).await?);
        results.extend(self.like_notes(&pattern, limit).await?);

        Ok(results)
    }

    async fn like_books(
        &self,
        pattern: &str,
        _query: &str,
        limit: i64,
    ) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT b.id AS id, b.title AS title,
                    COALESCE(NULLIF(b.description, ''), b.title) AS snippet,
                    b.id AS book_id, NULL AS work_id, NULL AS document_id
             FROM books b
             WHERE b.deleted_at IS NULL
               AND (b.title LIKE ? ESCAPE '\\'
                    OR b.authors_json LIKE ? ESCAPE '\\'
                    OR COALESCE(b.description, '') LIKE ? ESCAPE '\\')
             ORDER BY b.updated_at DESC
             LIMIT ?",
        )
        .bind(pattern)
        .bind(pattern)
        .bind(pattern)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter().map(|row| row_to_result(row, "book")).collect()
    }

    async fn like_chapters(
        &self,
        pattern: &str,
        limit: i64,
    ) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT c.id AS id, c.title AS title, b.title AS snippet,
                    c.book_id AS book_id, NULL AS work_id, NULL AS document_id
             FROM book_chapters c
             JOIN books b ON b.id = c.book_id
             WHERE b.deleted_at IS NULL AND c.title LIKE ? ESCAPE '\\'
             ORDER BY c.order_index
             LIMIT ?",
        )
        .bind(pattern)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "chapter"))
            .collect()
    }

    async fn like_documents(
        &self,
        pattern: &str,
        query: &str,
        limit: i64,
    ) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT d.id AS id, d.title AS title,
                    CASE
                      WHEN instr(lower(d.content_text), lower(?)) > 40
                        THEN substr(d.content_text, instr(lower(d.content_text), lower(?)) - 40, 180)
                      ELSE substr(d.content_text, 1, 180)
                    END AS snippet,
                    NULL AS book_id, d.work_id AS work_id, d.id AS document_id
             FROM documents d
             LEFT JOIN writer_works w ON w.id = d.work_id
             WHERE d.deleted_at IS NULL
               AND (d.work_id IS NULL OR w.deleted_at IS NULL)
               AND (d.title LIKE ? ESCAPE '\\' OR d.content_text LIKE ? ESCAPE '\\')
             ORDER BY d.updated_at DESC
             LIMIT ?",
        )
        .bind(query)
        .bind(query)
        .bind(pattern)
        .bind(pattern)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "document"))
            .collect()
    }

    async fn like_memos(&self, pattern: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT m.id AS id, m.title AS title, substr(m.content_text, 1, 180) AS snippet,
                    NULL AS book_id, NULL AS work_id, NULL AS document_id
             FROM memos m
             WHERE m.deleted_at IS NULL
               AND (m.title LIKE ? ESCAPE '\\' OR m.content_text LIKE ? ESCAPE '\\')
             ORDER BY m.updated_at DESC
             LIMIT ?",
        )
        .bind(pattern)
        .bind(pattern)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter().map(|row| row_to_result(row, "memo")).collect()
    }

    async fn like_characters(
        &self,
        pattern: &str,
        limit: i64,
    ) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT c.id AS id, c.name AS title,
                    COALESCE(NULLIF(c.intro_text, ''), NULLIF(c.aliases_text, ''), c.name) AS snippet,
                    NULL AS book_id, c.work_id AS work_id, NULL AS document_id
             FROM writer_characters c
             JOIN writer_works w ON w.id = c.work_id
             WHERE c.deleted_at IS NULL AND w.deleted_at IS NULL
               AND (c.name LIKE ? ESCAPE '\\'
                    OR c.aliases_text LIKE ? ESCAPE '\\'
                    OR c.intro_text LIKE ? ESCAPE '\\')
             ORDER BY c.updated_at DESC
             LIMIT ?",
        )
        .bind(pattern)
        .bind(pattern)
        .bind(pattern)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "character"))
            .collect()
    }

    async fn like_excerpts(
        &self,
        pattern: &str,
        limit: i64,
    ) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT e.id AS id,
                    COALESCE(NULLIF(e.note, ''), substr(e.content, 1, 80)) AS title,
                    substr(e.content, 1, 180) AS snippet,
                    e.book_id AS book_id, NULL AS work_id, e.document_id AS document_id
             FROM excerpts e
             WHERE e.deleted_at IS NULL
               AND (e.content LIKE ? ESCAPE '\\' OR COALESCE(e.note, '') LIKE ? ESCAPE '\\')
             ORDER BY e.updated_at DESC
             LIMIT ?",
        )
        .bind(pattern)
        .bind(pattern)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter()
            .map(|row| row_to_result(row, "excerpt"))
            .collect()
    }

    async fn like_notes(&self, pattern: &str, limit: i64) -> Result<Vec<SearchResult>, AppError> {
        let rows = sqlx::query(
            "SELECT n.id AS id,
                    COALESCE(NULLIF(n.title, ''), substr(n.content_text, 1, 80)) AS title,
                    substr(n.content_text, 1, 180) AS snippet,
                    NULL AS book_id, NULL AS work_id, NULL AS document_id
             FROM notes n
             WHERE n.deleted_at IS NULL
               AND (COALESCE(n.title, '') LIKE ? ESCAPE '\\' OR n.content_text LIKE ? ESCAPE '\\')
             ORDER BY n.updated_at DESC
             LIMIT ?",
        )
        .bind(pattern)
        .bind(pattern)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        rows.iter().map(|row| row_to_result(row, "note")).collect()
    }
}

fn row_to_result(row: &sqlx::sqlite::SqliteRow, kind: &str) -> Result<SearchResult, AppError> {
    Ok(SearchResult {
        kind: kind.to_string(),
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        snippet: row.try_get("snippet")?,
        match_count: row.try_get::<Option<i64>, _>("match_count").ok().flatten(),
        book_id: row.try_get("book_id")?,
        work_id: row.try_get("work_id")?,
        document_id: row.try_get("document_id")?,
    })
}

fn like_pattern(query: &str) -> String {
    let escaped = query
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");

    format!("%{escaped}%")
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
