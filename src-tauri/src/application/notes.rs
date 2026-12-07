use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::tags::{normalize_tag_names, ENTITY_TYPE_NOTE};
use crate::domain::note::Note;
use crate::error::AppError;
use crate::infrastructure::database::repositories::citation_repository::CitationRepository;
use crate::infrastructure::database::repositories::note_repository::NoteRepository;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;

const MAX_TITLE_CHARS: usize = 200;
const MAX_CONTENT_CHARS: usize = 100_000;
const MAX_QUERY_CHARS: usize = 100;
const MAX_CITATIONS: usize = 50;
const DEFAULT_LIMIT: i64 = 100;
const MAX_LIMIT: i64 = 200;

pub struct CreateNoteInput {
    pub title: Option<String>,
    pub content: String,
    pub tags: Vec<String>,
    pub citation_excerpt_ids: Vec<String>,
}

pub struct UpdateNoteInput {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub tags: Vec<String>,
    pub citation_excerpt_ids: Vec<String>,
}

pub struct ListNotesInput {
    pub tag_id: Option<String>,
    pub query: Option<String>,
    pub limit: Option<u32>,
}

pub struct NoteService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> NoteService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, input: CreateNoteInput) -> Result<Note, AppError> {
        let title = normalize_title(input.title)?;
        let content = normalize_content(&input.content)?;
        let names = normalize_tag_names(input.tags).map_err(invalid)?;
        let citation_ids = normalize_citation_ids(input.citation_excerpt_ids)?;
        ensure_citations_exist(self.pool, &citation_ids).await?;
        let now = Utc::now().to_rfc3339();
        let note = Note {
            id: Uuid::new_v4().to_string(),
            title,
            content,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
            tags: Vec::new(),
            citations: Vec::new(),
        };

        let mut tx = self.pool.begin().await?;
        NoteRepository::create_in(&mut tx, &note).await?;
        TagRepository::replace_entity_tags_in(&mut tx, ENTITY_TYPE_NOTE, &note.id, &names, &now)
            .await?;
        CitationRepository::replace_note_citations_in(&mut tx, &note.id, &citation_ids, &now)
            .await?;
        tx.commit().await?;

        self.get(&note.id).await
    }

    pub async fn list(&self, input: ListNotesInput) -> Result<Vec<Note>, AppError> {
        let limit = clamp_limit(input.limit);
        let tag_id = normalize_optional_id(input.tag_id, "标签 ID")?;
        let query = normalize_query(input.query)?;

        NoteRepository::new(self.pool)
            .list(tag_id.as_deref(), query.as_deref(), limit)
            .await
    }

    pub async fn update(&self, input: UpdateNoteInput) -> Result<Note, AppError> {
        let id = input.id.trim();
        ensure_id(id, "笔记 ID")?;

        if NoteRepository::new(self.pool).get(id).await?.is_none() {
            return Err(not_found());
        }

        let title = normalize_title(input.title)?;
        let content = normalize_content(&input.content)?;
        let names = normalize_tag_names(input.tags).map_err(invalid)?;
        let citation_ids = normalize_citation_ids(input.citation_excerpt_ids)?;
        ensure_citations_exist(self.pool, &citation_ids).await?;
        let now = Utc::now().to_rfc3339();

        let mut tx = self.pool.begin().await?;
        let updated =
            NoteRepository::update_in(&mut tx, id, title.as_deref(), &content, &now).await?;

        if !updated {
            return Err(not_found());
        }

        TagRepository::replace_entity_tags_in(&mut tx, ENTITY_TYPE_NOTE, id, &names, &now).await?;
        CitationRepository::replace_note_citations_in(&mut tx, id, &citation_ids, &now).await?;
        tx.commit().await?;

        self.get(id).await
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = id.trim();
        ensure_id(id, "笔记 ID")?;
        let now = Utc::now().to_rfc3339();

        let mut tx = self.pool.begin().await?;
        let deleted = NoteRepository::soft_delete_in(&mut tx, id, &now).await?;

        if !deleted {
            return Err(not_found());
        }

        CitationRepository::delete_for_note_in(&mut tx, id).await?;
        TagRepository::replace_entity_tags_in(&mut tx, ENTITY_TYPE_NOTE, id, &[], &now).await?;
        tx.commit().await?;

        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Note, AppError> {
        NoteRepository::new(self.pool)
            .get(id)
            .await?
            .ok_or_else(not_found)
    }
}

fn ensure_id(id: &str, field: &str) -> Result<(), AppError> {
    if id.is_empty() {
        return Err(invalid(format!("{field} 不能为空")));
    }

    if id.chars().count() > 64 {
        return Err(invalid(format!("{field} 过长")));
    }

    Ok(())
}

fn normalize_title(title: Option<String>) -> Result<Option<String>, AppError> {
    let Some(title) = title else {
        return Ok(None);
    };

    let title = title.trim();

    if title.is_empty() {
        return Ok(None);
    }

    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid(format!("笔记标题超过 {MAX_TITLE_CHARS} 个字符")));
    }

    if title.chars().any(char::is_control) {
        return Err(invalid("笔记标题包含控制字符"));
    }

    Ok(Some(title.to_string()))
}

fn normalize_content(content: &str) -> Result<String, AppError> {
    if content.trim().is_empty() {
        return Err(invalid("笔记内容不能为空"));
    }

    if content.chars().count() > MAX_CONTENT_CHARS {
        return Err(invalid(format!("笔记内容超过 {MAX_CONTENT_CHARS} 个字符")));
    }

    Ok(content.to_string())
}

fn normalize_optional_id(value: Option<String>, field: &str) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };

    let value = value.trim();

    if value.is_empty() {
        return Ok(None);
    }

    ensure_id(value, field)?;
    Ok(Some(value.to_string()))
}

fn normalize_query(query: Option<String>) -> Result<Option<String>, AppError> {
    let Some(query) = query else {
        return Ok(None);
    };

    let query = query.trim();

    if query.is_empty() {
        return Ok(None);
    }

    if query.chars().count() > MAX_QUERY_CHARS {
        return Err(invalid(format!("搜索词超过 {MAX_QUERY_CHARS} 个字符")));
    }

    Ok(Some(query.to_string()))
}

fn normalize_citation_ids(ids: Vec<String>) -> Result<Vec<String>, AppError> {
    let mut normalized: Vec<String> = Vec::new();

    for raw in ids {
        let id = raw.trim();

        if id.is_empty() {
            continue;
        }

        if id.chars().count() > 64 {
            return Err(citation_invalid("引用摘录 ID 过长"));
        }

        if !normalized.iter().any(|existing| existing == id) {
            normalized.push(id.to_string());
        }
    }

    if normalized.len() > MAX_CITATIONS {
        return Err(citation_invalid(format!(
            "单篇笔记最多引用 {MAX_CITATIONS} 条摘录"
        )));
    }

    Ok(normalized)
}

async fn ensure_citations_exist(pool: &SqlitePool, ids: &[String]) -> Result<(), AppError> {
    if ids.is_empty() {
        return Ok(());
    }

    let existing = CitationRepository::new(pool)
        .existing_excerpt_count(ids)
        .await?;

    if existing != ids.len() as i64 {
        return Err(AppError::business(
            "CITATION_EXCERPT_NOT_FOUND",
            "引用的摘录不存在或已删除",
        ));
    }

    Ok(())
}

fn citation_invalid(message: impl Into<String>) -> AppError {
    AppError::business("CITATION_INVALID_INPUT", message)
}

fn clamp_limit(limit: Option<u32>) -> i64 {
    match limit {
        Some(value) => i64::from(value).clamp(1, MAX_LIMIT),
        None => DEFAULT_LIMIT,
    }
}

fn not_found() -> AppError {
    AppError::business("NOTE_NOT_FOUND", "笔记不存在或已删除")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("NOTE_INVALID_INPUT", message)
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

    fn create_input(title: Option<&str>, content: &str, tags: &[&str]) -> CreateNoteInput {
        CreateNoteInput {
            title: title.map(str::to_string),
            content: content.to_string(),
            tags: tags.iter().map(|tag| tag.to_string()).collect(),
            citation_excerpt_ids: Vec::new(),
        }
    }

    #[tokio::test]
    async fn creates_updates_lists_and_deletes_notes_with_tags() {
        let pool = test_pool().await;
        let service = NoteService::new(&pool);

        let note = service
            .create(create_input(
                Some("  阅读方法  "),
                "# 标题\n\n正文",
                &["重点", "方法"],
            ))
            .await
            .expect("create");
        assert_eq!(note.title.as_deref(), Some("阅读方法"));
        assert_eq!(note.content, "# 标题\n\n正文");
        assert_eq!(note.tags.len(), 2);

        let list = service
            .list(ListNotesInput {
                tag_id: None,
                query: None,
                limit: Some(10),
            })
            .await
            .expect("list");
        assert_eq!(list.len(), 1);

        let tag_id = note.tags[0].id.clone();
        let by_tag = service
            .list(ListNotesInput {
                tag_id: Some(tag_id),
                query: None,
                limit: Some(10),
            })
            .await
            .expect("tag filter");
        assert_eq!(by_tag.len(), 1);

        let updated = service
            .update(UpdateNoteInput {
                id: note.id.clone(),
                title: Some("写作".to_string()),
                content: "新的内容".to_string(),
                tags: vec!["写作".to_string()],
                citation_excerpt_ids: Vec::new(),
            })
            .await
            .expect("update");
        assert_eq!(updated.title.as_deref(), Some("写作"));
        assert_eq!(updated.content, "新的内容");
        assert_eq!(updated.tags.len(), 1);
        assert_eq!(updated.tags[0].name, "写作");

        service.delete(&note.id).await.expect("delete");
        assert!(service
            .list(ListNotesInput {
                tag_id: None,
                query: None,
                limit: None,
            })
            .await
            .expect("list")
            .is_empty());
    }

    #[tokio::test]
    async fn searches_title_and_content() {
        let pool = test_pool().await;
        let service = NoteService::new(&pool);

        service
            .create(create_input(Some("阅读方法"), "如何做读书笔记", &[]))
            .await
            .expect("first");
        service
            .create(create_input(Some("写作"), "另一个主题", &[]))
            .await
            .expect("second");

        let by_title = service
            .list(ListNotesInput {
                tag_id: None,
                query: Some("写作".to_string()),
                limit: Some(10),
            })
            .await
            .expect("title");
        assert_eq!(by_title.len(), 1);

        let by_content = service
            .list(ListNotesInput {
                tag_id: None,
                query: Some("读书".to_string()),
                limit: Some(10),
            })
            .await
            .expect("content");
        assert_eq!(by_content.len(), 1);
    }

    #[tokio::test]
    async fn rejects_empty_content_and_missing_note() {
        let pool = test_pool().await;
        let service = NoteService::new(&pool);

        let error = service
            .create(create_input(None, "   ", &[]))
            .await
            .expect_err("empty");
        assert_eq!(error.code(), "NOTE_INVALID_INPUT");

        let error = service
            .update(UpdateNoteInput {
                id: "missing".to_string(),
                title: None,
                content: "内容".to_string(),
                tags: Vec::new(),
                citation_excerpt_ids: Vec::new(),
            })
            .await
            .expect_err("missing");
        assert_eq!(error.code(), "NOTE_NOT_FOUND");
    }

    #[tokio::test]
    async fn rejects_too_long_title_content_and_tags() {
        let pool = test_pool().await;
        let service = NoteService::new(&pool);

        let error = service
            .create(create_input(Some(&"长".repeat(201)), "内容", &[]))
            .await
            .expect_err("title");
        assert_eq!(error.code(), "NOTE_INVALID_INPUT");

        let too_many: Vec<String> = (0..9).map(|index| format!("标签{index}")).collect();
        let error = service
            .create(CreateNoteInput {
                title: None,
                content: "内容".to_string(),
                tags: too_many,
                citation_excerpt_ids: Vec::new(),
            })
            .await
            .expect_err("tags");
        assert_eq!(error.code(), "NOTE_INVALID_INPUT");
    }

    #[tokio::test]
    async fn creates_and_updates_note_citations() {
        let pool = test_pool().await;
        let service = NoteService::new(&pool);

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

        let note = service
            .create(CreateNoteInput {
                title: Some("引用笔记".to_string()),
                content: "正文".to_string(),
                tags: Vec::new(),
                citation_excerpt_ids: vec![" e2 ".to_string(), "e1".to_string(), "e2".to_string()],
            })
            .await
            .expect("create");
        assert_eq!(note.citations.len(), 2);
        assert_eq!(note.citations[0].id, "e2");
        assert_eq!(note.citations[0].book_title.as_deref(), Some("观澜"));

        let updated = service
            .update(UpdateNoteInput {
                id: note.id.clone(),
                title: note.title.clone(),
                content: note.content.clone(),
                tags: Vec::new(),
                citation_excerpt_ids: vec!["e1".to_string()],
            })
            .await
            .expect("update");
        assert_eq!(updated.citations.len(), 1);
        assert_eq!(updated.citations[0].id, "e1");

        service.delete(&note.id).await.expect("delete");
        let remaining: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM citations")
            .fetch_one(&pool)
            .await
            .expect("count");
        assert_eq!(remaining.0, 0);
    }

    #[tokio::test]
    async fn rejects_missing_citation_excerpt() {
        let pool = test_pool().await;
        let service = NoteService::new(&pool);

        let error = service
            .create(CreateNoteInput {
                title: None,
                content: "正文".to_string(),
                tags: Vec::new(),
                citation_excerpt_ids: vec!["missing".to_string()],
            })
            .await
            .expect_err("missing excerpt");
        assert_eq!(error.code(), "CITATION_EXCERPT_NOT_FOUND");
    }

    #[tokio::test]
    async fn rolls_back_note_when_citation_write_fails() {
        let pool = test_pool().await;

        sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES ('book-1', '观澜', '[]', 'txt', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");

        sqlx::query(
            "INSERT INTO excerpts
             (id, book_id, source_locator_json, content, created_at, updated_at)
             VALUES ('e1', 'book-1', '{\"type\":\"text\",\"chapter\":0,\"offset\":1}', '摘录', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed excerpt");

        // 用触发器让事务的最后一步失败，验证前面的写入会回滚。
        sqlx::query(
            "CREATE TRIGGER fail_citation_insert BEFORE INSERT ON citations
             BEGIN
                 SELECT RAISE(ABORT, 'forced citation failure');
             END",
        )
        .execute(&pool)
        .await
        .expect("trigger");

        let service = NoteService::new(&pool);
        let error = service
            .create(CreateNoteInput {
                title: Some("会失败的笔记".to_string()),
                content: "正文".to_string(),
                tags: vec!["临时标签".to_string()],
                citation_excerpt_ids: vec!["e1".to_string()],
            })
            .await
            .expect_err("citation insert should fail");
        assert_eq!(error.code(), "SYSTEM_DATABASE_ERROR");

        let notes: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM notes")
            .fetch_one(&pool)
            .await
            .expect("count notes");
        assert_eq!(notes.0, 0);

        let tags: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tags")
            .fetch_one(&pool)
            .await
            .expect("count tags");
        assert_eq!(tags.0, 0);
    }
}
