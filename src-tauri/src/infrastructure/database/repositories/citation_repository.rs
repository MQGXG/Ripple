use std::collections::HashMap;

use sqlx::{SqliteConnection, SqlitePool};
use uuid::Uuid;

use crate::domain::citation::{CitedExcerpt, CitedNote};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct CitedExcerptRow {
    source_id: String,
    id: String,
    book_id: Option<String>,
    locator_json: Option<String>,
    content: String,
    book_title: Option<String>,
    book_format: Option<String>,
}

#[derive(sqlx::FromRow)]
struct CitedNoteRow {
    target_id: String,
    id: String,
    title: Option<String>,
}

pub struct CitationRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> CitationRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    /// Replaces every excerpt citation owned by a note.
    ///
    /// The caller is responsible for validating that the excerpts exist.
    #[cfg(test)]
    pub async fn replace_note_citations(
        &self,
        note_id: &str,
        excerpt_ids: &[String],
        now: &str,
    ) -> Result<(), AppError> {
        let mut transaction = self.pool.begin().await?;
        Self::replace_note_citations_in(&mut transaction, note_id, excerpt_ids, now).await?;
        transaction.commit().await?;

        Ok(())
    }

    /// 在调用方给定的事务连接内替换笔记引用，不自行开启或提交事务。
    pub async fn replace_note_citations_in(
        conn: &mut SqliteConnection,
        note_id: &str,
        excerpt_ids: &[String],
        now: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            "DELETE FROM citations
             WHERE source_type = 'note' AND source_id = ? AND target_type = 'excerpt'",
        )
        .bind(note_id)
        .execute(&mut *conn)
        .await?;

        for excerpt_id in excerpt_ids {
            sqlx::query(
                "INSERT INTO citations
                 (id, source_type, source_id, target_type, target_id, locator_json, created_at)
                 VALUES (?, 'note', ?, 'excerpt', ?, NULL, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(note_id)
            .bind(excerpt_id)
            .bind(now)
            .execute(&mut *conn)
            .await?;
        }

        Ok(())
    }

    pub async fn cited_excerpts_for_notes(
        &self,
        note_ids: &[String],
    ) -> Result<HashMap<String, Vec<CitedExcerpt>>, AppError> {
        let mut grouped: HashMap<String, Vec<CitedExcerpt>> = HashMap::new();

        if note_ids.is_empty() {
            return Ok(grouped);
        }

        let placeholders = vec!["?"; note_ids.len()].join(", ");
        let sql = format!(
            "SELECT c.source_id, e.id, e.book_id, e.source_locator_json AS locator_json,
                    e.content, b.title AS book_title, b.source_format AS book_format
             FROM citations c
             JOIN excerpts e ON e.id = c.target_id AND e.deleted_at IS NULL
             LEFT JOIN books b ON b.id = e.book_id
             WHERE c.source_type = 'note' AND c.target_type = 'excerpt'
               AND c.source_id IN ({placeholders})
             ORDER BY c.rowid ASC"
        );

        let mut query = sqlx::query_as::<_, CitedExcerptRow>(&sql);

        for id in note_ids {
            query = query.bind(id);
        }

        for row in query.fetch_all(self.pool).await? {
            grouped
                .entry(row.source_id)
                .or_default()
                .push(CitedExcerpt {
                    id: row.id,
                    book_id: row.book_id,
                    locator_json: row.locator_json,
                    content: row.content,
                    book_title: row.book_title,
                    book_format: row.book_format,
                });
        }

        Ok(grouped)
    }

    pub async fn existing_excerpt_count(&self, excerpt_ids: &[String]) -> Result<i64, AppError> {
        if excerpt_ids.is_empty() {
            return Ok(0);
        }

        let placeholders = vec!["?"; excerpt_ids.len()].join(", ");
        let sql = format!(
            "SELECT COUNT(*) FROM excerpts
             WHERE deleted_at IS NULL AND id IN ({placeholders})"
        );
        let mut query = sqlx::query_scalar::<_, i64>(&sql);

        for id in excerpt_ids {
            query = query.bind(id);
        }

        Ok(query.fetch_one(self.pool).await?)
    }

    pub async fn cited_notes_for_excerpts(
        &self,
        excerpt_ids: &[String],
    ) -> Result<HashMap<String, Vec<CitedNote>>, AppError> {
        let mut grouped: HashMap<String, Vec<CitedNote>> = HashMap::new();

        if excerpt_ids.is_empty() {
            return Ok(grouped);
        }

        let placeholders = vec!["?"; excerpt_ids.len()].join(", ");
        let sql = format!(
            "SELECT c.target_id, n.id, n.title
             FROM citations c
             JOIN notes n ON n.id = c.source_id AND n.deleted_at IS NULL
             WHERE c.source_type = 'note' AND c.target_type = 'excerpt'
               AND c.target_id IN ({placeholders})
             ORDER BY c.rowid ASC"
        );

        let mut query = sqlx::query_as::<_, CitedNoteRow>(&sql);

        for id in excerpt_ids {
            query = query.bind(id);
        }

        for row in query.fetch_all(self.pool).await? {
            grouped.entry(row.target_id).or_default().push(CitedNote {
                id: row.id,
                title: row.title,
            });
        }

        Ok(grouped)
    }

    #[cfg(test)]
    pub async fn delete_for_note(&self, note_id: &str) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::delete_for_note_in(&mut conn, note_id).await
    }

    /// 在调用方给定的事务连接内删除笔记引用。
    pub async fn delete_for_note_in(
        conn: &mut SqliteConnection,
        note_id: &str,
    ) -> Result<(), AppError> {
        sqlx::query("DELETE FROM citations WHERE source_type = 'note' AND source_id = ?")
            .bind(note_id)
            .execute(&mut *conn)
            .await?;

        Ok(())
    }

    #[cfg(test)]
    pub async fn delete_for_excerpt(&self, excerpt_id: &str) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::delete_for_excerpt_in(&mut conn, excerpt_id).await
    }

    /// 在调用方给定的事务连接内删除摘录相关的引用。
    pub async fn delete_for_excerpt_in(
        conn: &mut SqliteConnection,
        excerpt_id: &str,
    ) -> Result<(), AppError> {
        sqlx::query("DELETE FROM citations WHERE target_type = 'excerpt' AND target_id = ?")
            .bind(excerpt_id)
            .execute(&mut *conn)
            .await?;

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

        sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES ('book-1', '观澜', '[]', 'txt', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");

        for (id, content) in [("e1", "第一段摘录"), ("e2", "第二段摘录")] {
            sqlx::query(
                "INSERT INTO excerpts
                 (id, book_id, source_locator_json, content, created_at, updated_at)
                 VALUES (?, 'book-1', '{\"type\":\"text\",\"chapter\":0,\"offset\":1}', ?, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .bind(content)
            .execute(&pool)
            .await
            .expect("seed excerpt");
        }

        for id in ["n1", "n2"] {
            sqlx::query(
                "INSERT INTO notes
                 (id, title, content_json, content_text, created_at, updated_at)
                 VALUES (?, NULL, '{}', '笔记', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .execute(&pool)
            .await
            .expect("seed note");
        }

        pool
    }

    #[tokio::test]
    async fn replaces_and_groups_note_citations_in_selection_order() {
        let pool = test_pool().await;
        let repo = CitationRepository::new(&pool);

        repo.replace_note_citations(
            "n1",
            &["e2".to_string(), "e1".to_string()],
            "2026-02-01T00:00:00Z",
        )
        .await
        .expect("citations");
        repo.replace_note_citations("n2", &["e1".to_string()], "2026-02-01T00:00:00Z")
            .await
            .expect("citations");

        let grouped = repo
            .cited_excerpts_for_notes(&["n1".to_string(), "n2".to_string()])
            .await
            .expect("grouped");

        assert_eq!(grouped["n1"].len(), 2);
        assert_eq!(grouped["n1"][0].id, "e2");
        assert_eq!(grouped["n1"][1].id, "e1");
        assert_eq!(grouped["n1"][0].book_title.as_deref(), Some("观澜"));
        assert_eq!(grouped["n2"].len(), 1);

        repo.replace_note_citations("n1", &["e1".to_string()], "2026-02-02T00:00:00Z")
            .await
            .expect("replace");
        let grouped = repo
            .cited_excerpts_for_notes(&["n1".to_string()])
            .await
            .expect("grouped");
        assert_eq!(grouped["n1"].len(), 1);
        assert_eq!(grouped["n1"][0].id, "e1");
    }

    #[tokio::test]
    async fn hides_soft_deleted_excerpts_and_cleans_up() {
        let pool = test_pool().await;
        let repo = CitationRepository::new(&pool);

        repo.replace_note_citations(
            "n1",
            &["e1".to_string(), "e2".to_string()],
            "2026-02-01T00:00:00Z",
        )
        .await
        .expect("citations");

        sqlx::query("UPDATE excerpts SET deleted_at = '2026-03-01T00:00:00Z' WHERE id = 'e2'")
            .execute(&pool)
            .await
            .expect("soft delete excerpt");

        let grouped = repo
            .cited_excerpts_for_notes(&["n1".to_string()])
            .await
            .expect("grouped");
        assert_eq!(grouped["n1"].len(), 1);
        assert_eq!(grouped["n1"][0].id, "e1");

        repo.delete_for_excerpt("e1")
            .await
            .expect("delete for excerpt");
        assert!(repo
            .cited_excerpts_for_notes(&["n1".to_string()])
            .await
            .expect("grouped")
            .is_empty());

        repo.replace_note_citations("n2", &["e1".to_string()], "2026-02-01T00:00:00Z")
            .await
            .expect("citations");
        repo.delete_for_note("n2").await.expect("delete for note");
        assert!(repo
            .cited_excerpts_for_notes(&["n2".to_string()])
            .await
            .expect("grouped")
            .is_empty());
    }

    #[tokio::test]
    async fn groups_notes_citing_excerpts_and_hides_deleted_notes() {
        let pool = test_pool().await;
        let repo = CitationRepository::new(&pool);

        repo.replace_note_citations(
            "n1",
            &["e1".to_string(), "e2".to_string()],
            "2026-02-01T00:00:00Z",
        )
        .await
        .expect("citations");
        repo.replace_note_citations("n2", &["e1".to_string()], "2026-02-01T00:00:00Z")
            .await
            .expect("citations");

        let grouped = repo
            .cited_notes_for_excerpts(&["e1".to_string(), "e2".to_string()])
            .await
            .expect("grouped");
        assert_eq!(grouped["e1"].len(), 2);
        assert_eq!(grouped["e1"][0].id, "n1");
        assert_eq!(grouped["e2"].len(), 1);

        sqlx::query("UPDATE notes SET deleted_at = '2026-03-01T00:00:00Z' WHERE id = 'n2'")
            .execute(&pool)
            .await
            .expect("soft delete note");

        let grouped = repo
            .cited_notes_for_excerpts(&["e1".to_string()])
            .await
            .expect("grouped");
        assert_eq!(grouped["e1"].len(), 1);
        assert_eq!(grouped["e1"][0].id, "n1");
    }
}
