use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::note::Note;
use crate::error::AppError;
use crate::infrastructure::database::repositories::citation_repository::CitationRepository;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;

const ENTITY_TYPE: &str = "note";

#[derive(sqlx::FromRow)]
struct NoteRow {
    id: String,
    title: Option<String>,
    content: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<NoteRow> for Note {
    fn from(row: NoteRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            content: row.content,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            tags: Vec::new(),
            citations: Vec::new(),
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT n.id, n.title, n.content_text AS content,
        n.created_at, n.updated_at, n.deleted_at
 FROM notes n";

pub struct NoteRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> NoteRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    #[cfg(test)]
    pub async fn create(&self, note: &Note) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::create_in(&mut conn, note).await
    }

    /// 在调用方给定的事务连接内插入笔记，用于保证跨仓储写入的原子性。
    pub async fn create_in(conn: &mut SqliteConnection, note: &Note) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO notes
             (id, title, content_json, content_text, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&note.id)
        .bind(&note.title)
        .bind(content_json(&note.content))
        .bind(&note.content)
        .bind(&note.created_at)
        .bind(&note.updated_at)
        .bind(&note.deleted_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn list(
        &self,
        tag_id: Option<&str>,
        query_text: Option<&str>,
        limit: i64,
    ) -> Result<Vec<Note>, AppError> {
        let mut sql = String::from(SELECT_COLUMNS);
        sql.push_str(" WHERE n.deleted_at IS NULL");

        if tag_id.is_some() {
            sql.push_str(
                " AND EXISTS (SELECT 1 FROM entity_tags et
                   WHERE et.entity_type = 'note' AND et.entity_id = n.id AND et.tag_id = ?)",
            );
        }

        if query_text.is_some() {
            sql.push_str(
                " AND (COALESCE(n.title, '') LIKE ? ESCAPE '\\' OR n.content_text LIKE ? ESCAPE '\\')",
            );
        }

        sql.push_str(" ORDER BY n.updated_at DESC, n.id DESC LIMIT ?");

        let mut query = sqlx::query_as::<_, NoteRow>(&sql);

        if let Some(tag_id) = tag_id {
            query = query.bind(tag_id);
        }

        if let Some(query_text) = query_text {
            let pattern = like_pattern(query_text);
            query = query.bind(pattern.clone()).bind(pattern);
        }

        query = query.bind(limit);

        let rows = query.fetch_all(self.pool).await?;
        let mut notes: Vec<Note> = rows.into_iter().map(Note::from).collect();
        self.attach_relations(&mut notes).await?;

        Ok(notes)
    }

    pub async fn get(&self, note_id: &str) -> Result<Option<Note>, AppError> {
        let row: Option<NoteRow> = sqlx::query_as(&format!(
            "{SELECT_COLUMNS} WHERE n.id = ? AND n.deleted_at IS NULL"
        ))
        .bind(note_id)
        .fetch_optional(self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let mut notes = vec![Note::from(row)];
        self.attach_relations(&mut notes).await?;

        Ok(notes.pop())
    }

    #[cfg(test)]
    pub async fn update(
        &self,
        note_id: &str,
        title: Option<&str>,
        content: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::update_in(&mut conn, note_id, title, content, updated_at).await
    }

    /// 在调用方给定的事务连接内更新笔记。
    pub async fn update_in(
        conn: &mut SqliteConnection,
        note_id: &str,
        title: Option<&str>,
        content: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE notes
             SET title = ?, content_json = ?, content_text = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(title)
        .bind(content_json(content))
        .bind(content)
        .bind(updated_at)
        .bind(note_id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn soft_delete(&self, note_id: &str, deleted_at: &str) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::soft_delete_in(&mut conn, note_id, deleted_at).await
    }

    /// 在调用方给定的事务连接内软删除笔记。
    pub async fn soft_delete_in(
        conn: &mut SqliteConnection,
        note_id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE notes
             SET deleted_at = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(note_id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn clear_tags(&self, note_id: &str, now: &str) -> Result<(), AppError> {
        TagRepository::new(self.pool)
            .replace_entity_tags(ENTITY_TYPE, note_id, &[], now)
            .await?;

        Ok(())
    }

    async fn attach_relations(&self, notes: &mut [Note]) -> Result<(), AppError> {
        if notes.is_empty() {
            return Ok(());
        }

        let ids: Vec<String> = notes.iter().map(|note| note.id.clone()).collect();
        let mut tags = TagRepository::new(self.pool)
            .tags_for_entities(ENTITY_TYPE, &ids)
            .await?;
        let mut citations = CitationRepository::new(self.pool)
            .cited_excerpts_for_notes(&ids)
            .await?;

        for note in notes {
            note.tags = tags.remove(&note.id).unwrap_or_default();
            note.citations = citations.remove(&note.id).unwrap_or_default();
        }

        Ok(())
    }
}

fn content_json(content: &str) -> String {
    serde_json::json!({ "type": "markdown", "text": content }).to_string()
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

        pool
    }

    fn note(id: &str, title: Option<&str>, content: &str, updated_at: &str) -> Note {
        Note {
            id: id.to_string(),
            title: title.map(str::to_string),
            content: content.to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: updated_at.to_string(),
            deleted_at: None,
            tags: Vec::new(),
            citations: Vec::new(),
        }
    }

    #[tokio::test]
    async fn creates_lists_updates_and_soft_deletes_notes() {
        let pool = test_pool().await;
        let repo = NoteRepository::new(&pool);

        repo.create(&note(
            "n1",
            Some("第一条"),
            "正文内容",
            "2026-01-01T00:00:00Z",
        ))
        .await
        .expect("create");
        repo.create(&note("n2", None, "另一条", "2026-01-02T00:00:00Z"))
            .await
            .expect("create");

        let list = repo.list(None, None, 10).await.expect("list");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "n2");
        assert_eq!(list[0].title, None);

        assert!(repo
            .update("n1", Some("改过"), "新内容", "2026-02-01T00:00:00Z")
            .await
            .expect("update"));
        let updated = repo.get("n1").await.expect("get").expect("note");
        assert_eq!(updated.title.as_deref(), Some("改过"));
        assert_eq!(updated.content, "新内容");

        assert!(repo
            .soft_delete("n1", "2026-03-01T00:00:00Z")
            .await
            .expect("delete"));
        assert!(repo.get("n1").await.expect("get").is_none());
        assert_eq!(repo.list(None, None, 10).await.expect("list").len(), 1);
    }

    #[tokio::test]
    async fn filters_notes_by_tag_and_keyword() {
        let pool = test_pool().await;
        let repo = NoteRepository::new(&pool);

        repo.create(&note(
            "n1",
            Some("阅读方法"),
            "如何做读书笔记",
            "2026-01-01T00:00:00Z",
        ))
        .await
        .expect("create");
        repo.create(&note(
            "n2",
            Some("写作"),
            "另一个主题",
            "2026-01-02T00:00:00Z",
        ))
        .await
        .expect("create");

        let tags = TagRepository::new(&pool)
            .replace_entity_tags("note", "n1", &["重点".to_string()], "2026-02-01T00:00:00Z")
            .await
            .expect("tags");

        let tagged = repo
            .list(Some(&tags[0].id), None, 10)
            .await
            .expect("tag filter");
        assert_eq!(tagged.len(), 1);
        assert_eq!(tagged[0].id, "n1");
        assert_eq!(tagged[0].tags[0].name, "重点");

        let by_title = repo.list(None, Some("写作"), 10).await.expect("title");
        assert_eq!(by_title.len(), 1);
        assert_eq!(by_title[0].id, "n2");

        let by_content = repo.list(None, Some("读书"), 10).await.expect("content");
        assert_eq!(by_content.len(), 1);
        assert_eq!(by_content[0].id, "n1");

        let by_wildcard = repo.list(None, Some("%"), 10).await.expect("wildcard");
        assert!(by_wildcard.is_empty());
    }

    #[tokio::test]
    async fn clearing_note_tags_prunes_orphans() {
        let pool = test_pool().await;
        let repo = NoteRepository::new(&pool);
        repo.create(&note("n1", None, "内容", "2026-01-01T00:00:00Z"))
            .await
            .expect("create");

        TagRepository::new(&pool)
            .replace_entity_tags("note", "n1", &["临时".to_string()], "2026-02-01T00:00:00Z")
            .await
            .expect("tags");
        assert_eq!(
            TagRepository::new(&pool)
                .list_usage("note")
                .await
                .expect("usage")
                .len(),
            1
        );

        repo.clear_tags("n1", "2026-02-02T00:00:00Z")
            .await
            .expect("clear");
        assert!(TagRepository::new(&pool)
            .list_usage("note")
            .await
            .expect("usage")
            .is_empty());
    }
}
