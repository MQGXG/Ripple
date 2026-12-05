use std::collections::HashMap;

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::annotation::Annotation;
use crate::domain::highlight::Highlight;
use crate::error::AppError;
use crate::infrastructure::database::repositories::annotation_repository::AnnotationRepository;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::database::repositories::highlight_repository::HighlightRepository;

const MAX_LOCATOR_CHARS: usize = 8_192;
const MAX_TEXT_CHARS: usize = 10_000;
const MAX_CONTENT_CHARS: usize = 10_000;
const ALLOWED_COLORS: [&str; 4] = ["yellow", "green", "blue", "pink"];

pub struct CreateHighlightInput {
    pub book_id: String,
    pub locator_json: String,
    pub selected_text: String,
    pub color: String,
}

pub struct UpdateHighlightInput {
    pub book_id: String,
    pub highlight_id: String,
    pub color: String,
}

pub struct CreateAnnotationInput {
    pub book_id: String,
    pub highlight_id: String,
    pub content: String,
}

pub struct UpdateAnnotationInput {
    pub book_id: String,
    pub annotation_id: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct HighlightWithAnnotations {
    pub highlight: Highlight,
    pub annotations: Vec<Annotation>,
}

pub struct AnnotationService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> AnnotationService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, book_id: &str) -> Result<Vec<HighlightWithAnnotations>, AppError> {
        let book_id = book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let highlights = HighlightRepository::new(self.pool)
            .list_by_book(book_id)
            .await?;
        let annotations = AnnotationRepository::new(self.pool)
            .list_by_book(book_id)
            .await?;
        let mut grouped: HashMap<String, Vec<Annotation>> = HashMap::new();

        for annotation in annotations {
            grouped
                .entry(annotation.highlight_id.clone())
                .or_default()
                .push(annotation);
        }

        Ok(highlights
            .into_iter()
            .map(|highlight| HighlightWithAnnotations {
                annotations: grouped.remove(&highlight.id).unwrap_or_default(),
                highlight,
            })
            .collect())
    }

    pub async fn create_highlight(
        &self,
        input: CreateHighlightInput,
    ) -> Result<Highlight, AppError> {
        let book_id = input.book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let locator = input.locator_json.trim();
        validate_locator(locator)?;

        let selected_text = input.selected_text.trim();

        if selected_text.is_empty() || selected_text.chars().count() > MAX_TEXT_CHARS {
            return Err(invalid("高亮文本为空或过长"));
        }

        let color = validate_color(&input.color)?;
        let now = Utc::now().to_rfc3339();
        let highlight = Highlight {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.to_string(),
            locator_json: locator.to_string(),
            selected_text: selected_text.to_string(),
            color: Some(color),
            created_at: now.clone(),
            updated_at: now,
            deleted_at: None,
        };

        HighlightRepository::new(self.pool)
            .create(&highlight)
            .await?;

        Ok(highlight)
    }

    pub async fn update_highlight(
        &self,
        input: UpdateHighlightInput,
    ) -> Result<Highlight, AppError> {
        let book_id = input.book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let color = validate_color(&input.color)?;
        let updated = HighlightRepository::new(self.pool)
            .update_color(
                book_id,
                input.highlight_id.trim(),
                &color,
                &Utc::now().to_rfc3339(),
            )
            .await?;

        if !updated {
            return Err(AppError::business(
                "ANNOTATION_HIGHLIGHT_NOT_FOUND",
                "高亮不存在或已删除",
            ));
        }

        HighlightRepository::new(self.pool)
            .get(input.highlight_id.trim())
            .await?
            .ok_or_else(|| {
                AppError::business("ANNOTATION_HIGHLIGHT_NOT_FOUND", "高亮不存在或已删除")
            })
    }

    pub async fn delete_highlight(
        &self,
        book_id: &str,
        highlight_id: &str,
    ) -> Result<(), AppError> {
        let book_id = book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let deleted = HighlightRepository::new(self.pool)
            .soft_delete_with_annotations(book_id, highlight_id.trim(), &Utc::now().to_rfc3339())
            .await?;

        if !deleted {
            return Err(AppError::business(
                "ANNOTATION_HIGHLIGHT_NOT_FOUND",
                "高亮不存在或已删除",
            ));
        }

        Ok(())
    }

    pub async fn create_annotation(
        &self,
        input: CreateAnnotationInput,
    ) -> Result<Annotation, AppError> {
        let book_id = input.book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let highlight_id = input.highlight_id.trim();
        let highlight = HighlightRepository::new(self.pool)
            .get(highlight_id)
            .await?
            .filter(|highlight| highlight.book_id == book_id)
            .ok_or_else(|| {
                AppError::business("ANNOTATION_HIGHLIGHT_NOT_FOUND", "高亮不存在或已删除")
            })?;

        let content = validate_content(&input.content)?;
        let now = Utc::now().to_rfc3339();
        let annotation = Annotation {
            id: Uuid::new_v4().to_string(),
            highlight_id: highlight.id,
            book_id: book_id.to_string(),
            content,
            created_at: now.clone(),
            updated_at: now,
            deleted_at: None,
        };

        AnnotationRepository::new(self.pool)
            .create(&annotation)
            .await?;

        Ok(annotation)
    }

    pub async fn update_annotation(
        &self,
        input: UpdateAnnotationInput,
    ) -> Result<Annotation, AppError> {
        let book_id = input.book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let content = validate_content(&input.content)?;
        let annotation_id = input.annotation_id.trim();
        let updated = AnnotationRepository::new(self.pool)
            .update_content(book_id, annotation_id, &content, &Utc::now().to_rfc3339())
            .await?;

        if !updated {
            return Err(AppError::business(
                "ANNOTATION_NOT_FOUND",
                "批注不存在或已删除",
            ));
        }

        AnnotationRepository::new(self.pool)
            .get(annotation_id)
            .await?
            .ok_or_else(|| AppError::business("ANNOTATION_NOT_FOUND", "批注不存在或已删除"))
    }

    pub async fn delete_annotation(
        &self,
        book_id: &str,
        annotation_id: &str,
    ) -> Result<(), AppError> {
        let book_id = book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let deleted = AnnotationRepository::new(self.pool)
            .soft_delete(book_id, annotation_id.trim(), &Utc::now().to_rfc3339())
            .await?;

        if !deleted {
            return Err(AppError::business(
                "ANNOTATION_NOT_FOUND",
                "批注不存在或已删除",
            ));
        }

        Ok(())
    }
}

async fn ensure_book_exists(pool: &SqlitePool, book_id: &str) -> Result<(), AppError> {
    if book_id.is_empty() || BookRepository::new(pool).get(book_id).await?.is_none() {
        return Err(AppError::business(
            "ANNOTATION_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
    }

    Ok(())
}

fn validate_locator(locator: &str) -> Result<(), AppError> {
    if locator.is_empty() || locator.chars().count() > MAX_LOCATOR_CHARS {
        return Err(invalid("高亮定位为空或过长"));
    }

    serde_json::from_str::<serde_json::Value>(locator)
        .map_err(|_| invalid("高亮定位不是合法 JSON"))?;

    Ok(())
}

fn validate_color(color: &str) -> Result<String, AppError> {
    let color = color.trim().to_ascii_lowercase();

    if !ALLOWED_COLORS.contains(&color.as_str()) {
        return Err(invalid("不支持的高亮颜色"));
    }

    Ok(color)
}

fn validate_content(content: &str) -> Result<String, AppError> {
    let content = content.trim();

    if content.is_empty() || content.chars().count() > MAX_CONTENT_CHARS {
        return Err(invalid("批注内容为空或过长"));
    }

    Ok(content.to_string())
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("ANNOTATION_INVALID_INPUT", message)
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
             VALUES ('book-1', '观澜', '[]', 'epub', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");

        pool
    }

    fn highlight_input() -> CreateHighlightInput {
        CreateHighlightInput {
            book_id: "book-1".to_string(),
            locator_json: r#"{"type":"epub","cfi":"epubcfi(/6/2!/4/2,/1:0,/1:10)"}"#.to_string(),
            selected_text: "被选中的文字".to_string(),
            color: "yellow".to_string(),
        }
    }

    #[tokio::test]
    async fn creates_highlights_with_annotations() {
        let pool = test_pool().await;
        let service = AnnotationService::new(&pool);

        let highlight = service
            .create_highlight(highlight_input())
            .await
            .expect("highlight");
        let annotation = service
            .create_annotation(CreateAnnotationInput {
                book_id: "book-1".to_string(),
                highlight_id: highlight.id.clone(),
                content: "我的批注".to_string(),
            })
            .await
            .expect("annotation");

        let list = service.list("book-1").await.expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].highlight.selected_text, "被选中的文字");
        assert_eq!(list[0].annotations.len(), 1);
        assert_eq!(list[0].annotations[0].id, annotation.id);
    }

    #[tokio::test]
    async fn updates_colors_and_annotations() {
        let pool = test_pool().await;
        let service = AnnotationService::new(&pool);
        let highlight = service
            .create_highlight(highlight_input())
            .await
            .expect("highlight");
        let annotation = service
            .create_annotation(CreateAnnotationInput {
                book_id: "book-1".to_string(),
                highlight_id: highlight.id.clone(),
                content: "旧批注".to_string(),
            })
            .await
            .expect("annotation");

        let updated = service
            .update_highlight(UpdateHighlightInput {
                book_id: "book-1".to_string(),
                highlight_id: highlight.id.clone(),
                color: "green".to_string(),
            })
            .await
            .expect("update color");
        assert_eq!(updated.color.as_deref(), Some("green"));

        let updated = service
            .update_annotation(UpdateAnnotationInput {
                book_id: "book-1".to_string(),
                annotation_id: annotation.id,
                content: "新批注".to_string(),
            })
            .await
            .expect("update note");
        assert_eq!(updated.content, "新批注");
    }

    #[tokio::test]
    async fn deleting_highlight_removes_annotations() {
        let pool = test_pool().await;
        let service = AnnotationService::new(&pool);
        let highlight = service
            .create_highlight(highlight_input())
            .await
            .expect("highlight");
        service
            .create_annotation(CreateAnnotationInput {
                book_id: "book-1".to_string(),
                highlight_id: highlight.id.clone(),
                content: "批注".to_string(),
            })
            .await
            .expect("annotation");

        service
            .delete_highlight("book-1", &highlight.id)
            .await
            .expect("delete");

        let list = service.list("book-1").await.expect("list");
        assert!(list.is_empty());

        let count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM annotations WHERE deleted_at IS NULL")
                .fetch_one(&pool)
                .await
                .expect("count");
        assert_eq!(count.0, 0);
    }

    #[tokio::test]
    async fn rejects_invalid_color_and_missing_highlight() {
        let pool = test_pool().await;
        let service = AnnotationService::new(&pool);

        let mut input = highlight_input();
        input.color = "red".to_string();
        let error = service
            .create_highlight(input)
            .await
            .expect_err("invalid color");
        assert_eq!(error.code(), "ANNOTATION_INVALID_INPUT");

        let error = service
            .create_annotation(CreateAnnotationInput {
                book_id: "book-1".to_string(),
                highlight_id: "missing".to_string(),
                content: "批注".to_string(),
            })
            .await
            .expect_err("missing highlight");
        assert_eq!(error.code(), "ANNOTATION_HIGHLIGHT_NOT_FOUND");
    }
}
