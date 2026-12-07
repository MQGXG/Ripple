use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::excerpt::Excerpt;
use crate::error::AppError;
use crate::infrastructure::database::repositories::citation_repository::CitationRepository;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;

#[derive(sqlx::FromRow)]
struct ExcerptRow {
    id: String,
    book_id: Option<String>,
    document_id: Option<String>,
    chapter_id: Option<String>,
    locator_json: Option<String>,
    content: String,
    note: Option<String>,
    book_title: Option<String>,
    book_format: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<ExcerptRow> for Excerpt {
    fn from(row: ExcerptRow) -> Self {
        Self {
            id: row.id,
            book_id: row.book_id,
            document_id: row.document_id,
            chapter_id: row.chapter_id,
            locator_json: row.locator_json,
            content: row.content,
            note: row.note,
            book_title: row.book_title,
            book_format: row.book_format,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            tags: Vec::new(),
            cited_by: Vec::new(),
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT e.id, e.book_id, e.document_id, e.chapter_id,
        e.source_locator_json AS locator_json, e.content, e.note, b.title AS book_title,
        b.source_format AS book_format, e.created_at, e.updated_at, e.deleted_at
 FROM excerpts e
 LEFT JOIN books b ON b.id = e.book_id";

pub struct ExcerptRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ExcerptRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, excerpt: &Excerpt) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO excerpts
             (id, book_id, document_id, chapter_id, source_locator_json, content, note,
              created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&excerpt.id)
        .bind(&excerpt.book_id)
        .bind(&excerpt.document_id)
        .bind(&excerpt.chapter_id)
        .bind(&excerpt.locator_json)
        .bind(&excerpt.content)
        .bind(&excerpt.note)
        .bind(&excerpt.created_at)
        .bind(&excerpt.updated_at)
        .bind(&excerpt.deleted_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn list(
        &self,
        book_id: Option<&str>,
        tag_id: Option<&str>,
        query_text: Option<&str>,
        limit: i64,
    ) -> Result<Vec<Excerpt>, AppError> {
        let mut sql = String::from(SELECT_COLUMNS);
        sql.push_str(" WHERE e.deleted_at IS NULL AND b.deleted_at IS NULL");

        if book_id.is_some() {
            sql.push_str(" AND e.book_id = ?");
        }

        if tag_id.is_some() {
            sql.push_str(
                " AND EXISTS (SELECT 1 FROM entity_tags et
                   WHERE et.entity_type = 'excerpt' AND et.entity_id = e.id AND et.tag_id = ?)",
            );
        }

        if query_text.is_some() {
            sql.push_str(
                " AND (e.content LIKE ? ESCAPE '\\' OR COALESCE(e.note, '') LIKE ? ESCAPE '\\')",
            );
        }

        sql.push_str(" ORDER BY e.created_at DESC, e.id DESC LIMIT ?");

        let mut query = sqlx::query_as::<_, ExcerptRow>(&sql);

        if let Some(book_id) = book_id {
            query = query.bind(book_id);
        }

        if let Some(tag_id) = tag_id {
            query = query.bind(tag_id);
        }

        if let Some(query_text) = query_text {
            let pattern = like_pattern(query_text);
            query = query.bind(pattern.clone()).bind(pattern);
        }

        query = query.bind(limit);

        let rows = query.fetch_all(self.pool).await?;
        let mut excerpts: Vec<Excerpt> = rows.into_iter().map(Excerpt::from).collect();
        self.attach_relations(&mut excerpts).await?;

        Ok(excerpts)
    }

    pub async fn get(&self, book_id: &str, excerpt_id: &str) -> Result<Option<Excerpt>, AppError> {
        let row: Option<ExcerptRow> = sqlx::query_as(&format!(
            "{SELECT_COLUMNS}
             WHERE e.id = ? AND e.book_id = ? AND e.deleted_at IS NULL"
        ))
        .bind(excerpt_id)
        .bind(book_id)
        .fetch_optional(self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let mut excerpts = vec![Excerpt::from(row)];
        self.attach_relations(&mut excerpts).await?;

        Ok(excerpts.pop())
    }

    async fn attach_relations(&self, excerpts: &mut [Excerpt]) -> Result<(), AppError> {
        if excerpts.is_empty() {
            return Ok(());
        }

        let ids: Vec<String> = excerpts.iter().map(|excerpt| excerpt.id.clone()).collect();
        let mut tags = TagRepository::new(self.pool)
            .tags_for_entities("excerpt", &ids)
            .await?;
        let mut cited_by = CitationRepository::new(self.pool)
            .cited_notes_for_excerpts(&ids)
            .await?;

        for excerpt in excerpts {
            excerpt.tags = tags.remove(&excerpt.id).unwrap_or_default();
            excerpt.cited_by = cited_by.remove(&excerpt.id).unwrap_or_default();
        }

        Ok(())
    }

    pub async fn update_note(
        &self,
        book_id: &str,
        excerpt_id: &str,
        note: Option<&str>,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE excerpts
             SET note = ?, updated_at = ?
             WHERE id = ? AND book_id = ? AND deleted_at IS NULL",
        )
        .bind(note)
        .bind(updated_at)
        .bind(excerpt_id)
        .bind(book_id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn soft_delete(
        &self,
        book_id: &str,
        excerpt_id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::soft_delete_in(&mut conn, book_id, excerpt_id, deleted_at).await
    }

    /// 在调用方给定的事务连接内软删除摘录。
    pub async fn soft_delete_in(
        conn: &mut SqliteConnection,
        book_id: &str,
        excerpt_id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE excerpts
             SET deleted_at = ?, updated_at = ?
             WHERE id = ? AND book_id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(excerpt_id)
        .bind(book_id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}

fn like_pattern(query: &str) -> String {
    let escaped = query
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");

    format!("%{escaped}%")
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

        for (id, title) in [("book-1", "观澜"), ("book-2", "知微")] {
            sqlx::query(
                "INSERT INTO books
                 (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
                 VALUES (?, ?, '[]', 'epub', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .bind(title)
            .execute(&pool)
            .await
            .expect("seed book");
        }

        pool
    }

    fn excerpt(id: &str, book_id: &str, created_at: &str) -> Excerpt {
        Excerpt {
            id: id.to_string(),
            book_id: Some(book_id.to_string()),
            document_id: None,
            chapter_id: None,
            locator_json: Some(r#"{"type":"text","chapter":0,"offset":1,"length":4}"#.to_string()),
            content: "摘录内容".to_string(),
            note: None,
            book_title: None,
            book_format: None,
            created_at: created_at.to_string(),
            updated_at: created_at.to_string(),
            deleted_at: None,
            tags: Vec::new(),
            cited_by: Vec::new(),
        }
    }

    #[tokio::test]
    async fn creates_and_lists_excerpts_newest_first() {
        let pool = test_pool().await;
        let repo = ExcerptRepository::new(&pool);

        repo.create(&excerpt("e1", "book-1", "2026-01-01T00:00:00Z"))
            .await
            .expect("create");
        repo.create(&excerpt("e2", "book-1", "2026-01-02T00:00:00Z"))
            .await
            .expect("create");
        repo.create(&excerpt("e3", "book-2", "2026-01-03T00:00:00Z"))
            .await
            .expect("create");

        let list = repo
            .list(Some("book-1"), None, None, 10)
            .await
            .expect("list");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "e2");
        assert_eq!(list[0].book_title.as_deref(), Some("观澜"));

        let recent = repo.list(None, None, None, 10).await.expect("recent");
        assert_eq!(recent.len(), 3);
        assert_eq!(recent[0].id, "e3");
    }

    #[tokio::test]
    async fn filters_by_tag_and_keyword_with_attached_tags() {
        let pool = test_pool().await;
        let repo = ExcerptRepository::new(&pool);

        repo.create(&excerpt("e1", "book-1", "2026-01-01T00:00:00Z"))
            .await
            .expect("create");
        repo.create(&excerpt("e2", "book-1", "2026-01-02T00:00:00Z"))
            .await
            .expect("create");

        sqlx::query(
            "UPDATE excerpts SET content = '需要牢记的一句', note = '来源备注' WHERE id = 'e1'",
        )
        .execute(&pool)
        .await
        .expect("update content");
        sqlx::query("UPDATE excerpts SET content = '另一段内容' WHERE id = 'e2'")
            .execute(&pool)
            .await
            .expect("update content");

        let tags = TagRepository::new(&pool)
            .replace_entity_tags(
                "excerpt",
                "e1",
                &["重点".to_string()],
                "2026-02-01T00:00:00Z",
            )
            .await
            .expect("tags");
        let tag_id = tags[0].id.clone();

        let tagged = repo
            .list(None, Some(&tag_id), None, 10)
            .await
            .expect("tag filter");
        assert_eq!(tagged.len(), 1);
        assert_eq!(tagged[0].id, "e1");
        assert_eq!(tagged[0].tags.len(), 1);
        assert_eq!(tagged[0].tags[0].name, "重点");

        let by_content = repo
            .list(None, None, Some("牢记"), 10)
            .await
            .expect("content");
        assert_eq!(by_content.len(), 1);
        assert_eq!(by_content[0].id, "e1");

        let by_note = repo.list(None, None, Some("来源"), 10).await.expect("note");
        assert_eq!(by_note.len(), 1);
        assert_eq!(by_note[0].id, "e1");

        let by_like_wildcard = repo
            .list(None, None, Some("%"), 10)
            .await
            .expect("wildcard");
        assert!(by_like_wildcard.is_empty());
    }

    #[tokio::test]
    async fn updates_note_and_soft_deletes_within_book() {
        let pool = test_pool().await;
        let repo = ExcerptRepository::new(&pool);
        repo.create(&excerpt("e1", "book-1", "2026-01-01T00:00:00Z"))
            .await
            .expect("create");

        assert!(repo
            .update_note("book-1", "e1", Some("新的备注"), "2026-02-01T00:00:00Z")
            .await
            .expect("update"));
        let updated = repo
            .get("book-1", "e1")
            .await
            .expect("get")
            .expect("excerpt");
        assert_eq!(updated.note.as_deref(), Some("新的备注"));

        assert!(!repo
            .soft_delete("book-2", "e1", "2026-03-01T00:00:00Z")
            .await
            .expect("wrong book"));
        assert!(repo
            .soft_delete("book-1", "e1", "2026-03-01T00:00:00Z")
            .await
            .expect("delete"));
        assert!(repo
            .list(Some("book-1"), None, None, 10)
            .await
            .expect("list")
            .is_empty());
    }
}
