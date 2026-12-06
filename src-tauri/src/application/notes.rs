use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::tags::{normalize_tag_names, ENTITY_TYPE_NOTE};
use crate::domain::note::Note;
use crate::error::AppError;
use crate::infrastructure::database::repositories::note_repository::NoteRepository;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;

const MAX_TITLE_CHARS: usize = 200;
const MAX_CONTENT_CHARS: usize = 100_000;
const MAX_QUERY_CHARS: usize = 100;
const DEFAULT_LIMIT: i64 = 100;
const MAX_LIMIT: i64 = 200;

pub struct CreateNoteInput {
    pub title: Option<String>,
    pub content: String,
    pub tags: Vec<String>,
}

pub struct UpdateNoteInput {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub tags: Vec<String>,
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
        let now = Utc::now().to_rfc3339();
        let note = Note {
            id: Uuid::new_v4().to_string(),
            title,
            content,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
            tags: Vec::new(),
        };

        NoteRepository::new(self.pool).create(&note).await?;
        TagRepository::new(self.pool)
            .replace_entity_tags(ENTITY_TYPE_NOTE, &note.id, &names, &now)
            .await?;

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
        let now = Utc::now().to_rfc3339();

        let updated = NoteRepository::new(self.pool)
            .update(id, title.as_deref(), &content, &now)
            .await?;

        if !updated {
            return Err(not_found());
        }

        TagRepository::new(self.pool)
            .replace_entity_tags(ENTITY_TYPE_NOTE, id, &names, &now)
            .await?;

        self.get(id).await
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = id.trim();
        ensure_id(id, "笔记 ID")?;
        let now = Utc::now().to_rfc3339();

        let deleted = NoteRepository::new(self.pool).soft_delete(id, &now).await?;

        if !deleted {
            return Err(not_found());
        }

        NoteRepository::new(self.pool).clear_tags(id, &now).await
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
            })
            .await
            .expect_err("tags");
        assert_eq!(error.code(), "NOTE_INVALID_INPUT");
    }
}
