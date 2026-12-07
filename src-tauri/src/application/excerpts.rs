use std::collections::HashSet;
use std::fmt::Write as FmtWrite;
use std::path::Path;

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::excerpt::Excerpt;
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::database::repositories::citation_repository::CitationRepository;
use crate::infrastructure::database::repositories::excerpt_repository::ExcerptRepository;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;

const MAX_CONTENT_CHARS: usize = 20_000;
const MAX_NOTE_CHARS: usize = 4_000;
const MAX_LOCATOR_CHARS: usize = 8_192;
const MAX_QUERY_CHARS: usize = 100;
const DEFAULT_LIMIT: i64 = 100;
const MAX_LIMIT: i64 = 200;
const MAX_EXPORT_LIMIT: i64 = 5_000;
const MAX_BATCH_ITEMS: usize = 200;
const MAX_EXPORT_PATH_CHARS: usize = 4_096;
const MAX_TAGS_PER_EXCERPT: usize = 8;

pub struct CreateExcerptInput {
    pub book_id: String,
    pub locator_json: String,
    pub content: String,
    pub note: Option<String>,
}

pub struct ListExcerptsInput {
    pub book_id: Option<String>,
    pub tag_id: Option<String>,
    pub query: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct ExcerptRef {
    pub book_id: String,
    pub excerpt_id: String,
}

pub struct ExportExcerptsInput {
    pub format: String,
    pub book_id: Option<String>,
    pub tag_id: Option<String>,
    pub query: Option<String>,
    pub path: String,
}

pub struct BatchExcerptInput {
    pub items: Vec<ExcerptRef>,
}

pub struct BatchAddTagsInput {
    pub items: Vec<ExcerptRef>,
    pub tags: Vec<String>,
}

pub struct ExportExcerptsResult {
    pub count: usize,
    pub path: String,
}

pub struct ExcerptService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ExcerptService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, input: CreateExcerptInput) -> Result<Excerpt, AppError> {
        let book_id = input.book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let locator = input.locator_json.trim();

        if locator.is_empty() || locator.chars().count() > MAX_LOCATOR_CHARS {
            return Err(invalid("摘录定位为空或过长"));
        }

        serde_json::from_str::<serde_json::Value>(locator)
            .map_err(|_| invalid("摘录定位不是合法 JSON"))?;

        let content = input.content.trim();

        if content.is_empty() {
            return Err(invalid("摘录内容不能为空"));
        }

        if content.chars().count() > MAX_CONTENT_CHARS {
            return Err(invalid(format!("摘录内容超过 {MAX_CONTENT_CHARS} 个字符")));
        }

        let now = Utc::now().to_rfc3339();
        let excerpt = Excerpt {
            id: Uuid::new_v4().to_string(),
            book_id: Some(book_id.to_string()),
            document_id: None,
            chapter_id: None,
            locator_json: Some(locator.to_string()),
            content: content.to_string(),
            note: normalize_note(input.note)?,
            book_title: None,
            book_format: None,
            created_at: now.clone(),
            updated_at: now,
            deleted_at: None,
            tags: Vec::new(),
            cited_by: Vec::new(),
        };

        ExcerptRepository::new(self.pool).create(&excerpt).await?;

        ExcerptRepository::new(self.pool)
            .get(book_id, &excerpt.id)
            .await?
            .ok_or_else(|| AppError::business("EXCERPT_NOT_FOUND", "摘录不存在或已删除"))
    }

    pub async fn list(&self, input: ListExcerptsInput) -> Result<Vec<Excerpt>, AppError> {
        let limit = clamp_limit(input.limit);
        let book_id = normalize_optional_id(input.book_id, "书籍 ID")?;
        let tag_id = normalize_optional_id(input.tag_id, "标签 ID")?;
        let query = normalize_query(input.query)?;

        ExcerptRepository::new(self.pool)
            .list(
                book_id.as_deref(),
                tag_id.as_deref(),
                query.as_deref(),
                limit,
            )
            .await
    }

    pub async fn set_tags(
        &self,
        book_id: &str,
        excerpt_id: &str,
        tags: Vec<String>,
    ) -> Result<Excerpt, AppError> {
        let book_id = book_id.trim();
        let excerpt_id = excerpt_id.trim();
        ensure_id(book_id, "书籍 ID")?;
        ensure_id(excerpt_id, "摘录 ID")?;

        if ExcerptRepository::new(self.pool)
            .get(book_id, excerpt_id)
            .await?
            .is_none()
        {
            return Err(AppError::business(
                "EXCERPT_NOT_FOUND",
                "摘录不存在或已删除",
            ));
        }

        let names = crate::application::tags::normalize_tag_names(tags).map_err(invalid)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        TagRepository::replace_entity_tags_in(
            &mut tx,
            crate::application::tags::ENTITY_TYPE_EXCERPT,
            excerpt_id,
            &names,
            &now,
        )
        .await?;
        tx.commit().await?;

        ExcerptRepository::new(self.pool)
            .get(book_id, excerpt_id)
            .await?
            .ok_or_else(|| AppError::business("EXCERPT_NOT_FOUND", "摘录不存在或已删除"))
    }

    pub async fn update_note(
        &self,
        book_id: &str,
        excerpt_id: &str,
        note: Option<String>,
    ) -> Result<Excerpt, AppError> {
        let book_id = book_id.trim();
        let excerpt_id = excerpt_id.trim();
        ensure_id(book_id, "书籍 ID")?;
        ensure_id(excerpt_id, "摘录 ID")?;

        let updated = ExcerptRepository::new(self.pool)
            .update_note(
                book_id,
                excerpt_id,
                normalize_note(note)?.as_deref(),
                &Utc::now().to_rfc3339(),
            )
            .await?;

        if !updated {
            return Err(AppError::business(
                "EXCERPT_NOT_FOUND",
                "摘录不存在或已删除",
            ));
        }

        ExcerptRepository::new(self.pool)
            .get(book_id, excerpt_id)
            .await?
            .ok_or_else(|| AppError::business("EXCERPT_NOT_FOUND", "摘录不存在或已删除"))
    }

    pub async fn delete(&self, book_id: &str, excerpt_id: &str) -> Result<(), AppError> {
        let book_id = book_id.trim();
        let excerpt_id = excerpt_id.trim();
        ensure_id(book_id, "书籍 ID")?;
        ensure_id(excerpt_id, "摘录 ID")?;

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let deleted = ExcerptRepository::soft_delete_in(&mut tx, book_id, excerpt_id, &now).await?;

        if !deleted {
            return Err(AppError::business(
                "EXCERPT_NOT_FOUND",
                "摘录不存在或已删除",
            ));
        }

        TagRepository::replace_entity_tags_in(
            &mut tx,
            crate::application::tags::ENTITY_TYPE_EXCERPT,
            excerpt_id,
            &[],
            &now,
        )
        .await?;
        CitationRepository::delete_for_excerpt_in(&mut tx, excerpt_id).await?;
        tx.commit().await?;

        Ok(())
    }

    pub async fn delete_many(&self, input: BatchExcerptInput) -> Result<usize, AppError> {
        let items = normalize_batch_items(input.items)?;
        let repository = ExcerptRepository::new(self.pool);

        for item in &items {
            if repository
                .get(&item.book_id, &item.excerpt_id)
                .await?
                .is_none()
            {
                return Err(AppError::business(
                    "EXCERPT_NOT_FOUND",
                    "摘录不存在或已删除",
                ));
            }
        }

        // 校验全部通过后再在同一事务内写入：任一失败整体回滚，不留部分删除。
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        for item in &items {
            let deleted =
                ExcerptRepository::soft_delete_in(&mut tx, &item.book_id, &item.excerpt_id, &now)
                    .await?;

            if !deleted {
                return Err(AppError::business(
                    "EXCERPT_NOT_FOUND",
                    "摘录不存在或已删除",
                ));
            }

            TagRepository::replace_entity_tags_in(
                &mut tx,
                crate::application::tags::ENTITY_TYPE_EXCERPT,
                &item.excerpt_id,
                &[],
                &now,
            )
            .await?;
            CitationRepository::delete_for_excerpt_in(&mut tx, &item.excerpt_id).await?;
        }

        tx.commit().await?;

        Ok(items.len())
    }

    pub async fn add_tags_many(&self, input: BatchAddTagsInput) -> Result<usize, AppError> {
        let items = normalize_batch_items(input.items)?;
        let names = crate::application::tags::normalize_tag_names(input.tags).map_err(invalid)?;

        if names.is_empty() {
            return Err(invalid("批量添加标签至少需要一个标签"));
        }

        let repository = ExcerptRepository::new(self.pool);
        let mut updates: Vec<(String, Vec<String>)> = Vec::with_capacity(items.len());

        // 先读取并合并所有目标摘录，全部校验通过后再统一写入。
        for item in &items {
            let excerpt = repository
                .get(&item.book_id, &item.excerpt_id)
                .await?
                .ok_or_else(|| AppError::business("EXCERPT_NOT_FOUND", "摘录不存在或已删除"))?;
            let mut merged: Vec<String> = excerpt.tags.into_iter().map(|tag| tag.name).collect();

            for name in &names {
                if !merged
                    .iter()
                    .any(|existing| existing.to_lowercase() == name.to_lowercase())
                {
                    merged.push(name.clone());
                }
            }

            if merged.len() > MAX_TAGS_PER_EXCERPT {
                return Err(invalid(format!(
                    "单条摘录最多 {MAX_TAGS_PER_EXCERPT} 个标签"
                )));
            }

            updates.push((item.excerpt_id.clone(), merged));
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        for (excerpt_id, merged) in &updates {
            TagRepository::replace_entity_tags_in(
                &mut tx,
                crate::application::tags::ENTITY_TYPE_EXCERPT,
                excerpt_id,
                merged,
                &now,
            )
            .await?;
        }

        tx.commit().await?;

        Ok(items.len())
    }

    pub async fn export(
        &self,
        input: ExportExcerptsInput,
    ) -> Result<ExportExcerptsResult, AppError> {
        let format = input.format.trim().to_lowercase();

        if format != "markdown" && format != "json" {
            return Err(invalid("导出格式只支持 markdown 或 json"));
        }

        let path = input.path.trim();

        if path.is_empty() || path.chars().count() > MAX_EXPORT_PATH_CHARS {
            return Err(invalid("导出路径为空或过长"));
        }

        let target = Path::new(path);

        if target.is_dir() {
            return Err(invalid("导出路径不能是目录"));
        }

        let parent = target
            .parent()
            .ok_or_else(|| invalid("导出路径缺少父目录"))?;

        if !parent.exists() {
            return Err(invalid("导出目录不存在"));
        }

        let book_id = normalize_optional_id(input.book_id, "书籍 ID")?;
        let tag_id = normalize_optional_id(input.tag_id, "标签 ID")?;
        let query = normalize_query(input.query)?;

        if let Some(book_id) = book_id.as_deref() {
            ensure_book_exists(self.pool, book_id).await?;
        }

        let excerpts = ExcerptRepository::new(self.pool)
            .list(
                book_id.as_deref(),
                tag_id.as_deref(),
                query.as_deref(),
                MAX_EXPORT_LIMIT,
            )
            .await?;

        let exported_at = Utc::now().to_rfc3339();
        let content = if format == "markdown" {
            render_markdown(&excerpts, &exported_at)
        } else {
            render_json(&excerpts, &exported_at)?
        };

        std::fs::write(target, content)
            .map_err(|_| AppError::business("EXCERPT_EXPORT_FAILED", "写入导出文件失败"))?;

        Ok(ExportExcerptsResult {
            count: excerpts.len(),
            path: path.to_string(),
        })
    }
}

fn normalize_batch_items(items: Vec<ExcerptRef>) -> Result<Vec<ExcerptRef>, AppError> {
    if items.is_empty() {
        return Err(invalid("请选择至少一条摘录"));
    }

    if items.len() > MAX_BATCH_ITEMS {
        return Err(invalid(format!("一次最多处理 {MAX_BATCH_ITEMS} 条摘录")));
    }

    let mut seen = HashSet::new();
    let mut normalized = Vec::with_capacity(items.len());

    for item in items {
        let book_id = item.book_id.trim();
        let excerpt_id = item.excerpt_id.trim();
        ensure_id(book_id, "书籍 ID")?;
        ensure_id(excerpt_id, "摘录 ID")?;

        if seen.insert((book_id.to_string(), excerpt_id.to_string())) {
            normalized.push(ExcerptRef {
                book_id: book_id.to_string(),
                excerpt_id: excerpt_id.to_string(),
            });
        }
    }

    Ok(normalized)
}

fn render_markdown(excerpts: &[Excerpt], exported_at: &str) -> String {
    let mut output = String::new();
    let _ = writeln!(output, "# 观澜摘录");
    let _ = writeln!(output, "\n导出时间：{exported_at}  ");
    let _ = writeln!(output, "共 {} 条\n", excerpts.len());
    let mut last_book: Option<&str> = None;

    for excerpt in excerpts {
        let book = excerpt.book_title.as_deref().unwrap_or("未知书籍");

        if last_book != Some(book) {
            let format = excerpt
                .book_format
                .as_deref()
                .map(|value| value.to_uppercase());
            let _ = match format {
                Some(format) => writeln!(output, "## {book} · {format}\n"),
                None => writeln!(output, "## {book}\n"),
            };
            last_book = Some(book);
        }

        let _ = writeln!(
            output,
            "- 时间：{}",
            excerpt
                .created_at
                .get(..16)
                .unwrap_or(&excerpt.created_at)
                .replace('T', " ")
        );
        let _ = writeln!(output);

        for line in excerpt.content.lines() {
            let _ = writeln!(output, "> {line}");
        }

        if let Some(note) = excerpt
            .note
            .as_deref()
            .map(str::trim)
            .filter(|note| !note.is_empty())
        {
            let _ = writeln!(output, "\n**备注**：{note}");
        }

        if !excerpt.tags.is_empty() {
            let tags = excerpt
                .tags
                .iter()
                .map(|tag| tag.name.as_str())
                .collect::<Vec<_>>()
                .join("、");
            let _ = writeln!(output, "\n**标签**：{tags}");
        }

        let _ = writeln!(output);
    }

    output
}

fn render_json(excerpts: &[Excerpt], exported_at: &str) -> Result<String, AppError> {
    let items = excerpts
        .iter()
        .map(|excerpt| {
            serde_json::json!({
                "id": excerpt.id,
                "bookId": excerpt.book_id,
                "bookTitle": excerpt.book_title,
                "bookFormat": excerpt.book_format,
                "locatorJson": excerpt.locator_json,
                "content": excerpt.content,
                "note": excerpt.note,
                "tags": excerpt.tags.iter().map(|tag| tag.name.as_str()).collect::<Vec<_>>(),
                "createdAt": excerpt.created_at,
                "updatedAt": excerpt.updated_at,
            })
        })
        .collect::<Vec<_>>();

    serde_json::to_string_pretty(&serde_json::json!({
        "exportedAt": exported_at,
        "count": excerpts.len(),
        "excerpts": items,
    }))
    .map_err(|_| AppError::business("EXCERPT_EXPORT_FAILED", "生成导出内容失败"))
}

async fn ensure_book_exists(pool: &SqlitePool, book_id: &str) -> Result<(), AppError> {
    ensure_id(book_id, "书籍 ID")?;

    if BookRepository::new(pool).get(book_id).await?.is_none() {
        return Err(AppError::business(
            "EXCERPT_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
    }

    Ok(())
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

fn normalize_note(note: Option<String>) -> Result<Option<String>, AppError> {
    let Some(note) = note else {
        return Ok(None);
    };

    let note = note.trim();

    if note.is_empty() {
        return Ok(None);
    }

    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(invalid(format!("摘录备注超过 {MAX_NOTE_CHARS} 个字符")));
    }

    Ok(Some(note.to_string()))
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

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("EXCERPT_INVALID_INPUT", message)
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

        pool
    }

    fn input(content: &str, note: Option<&str>) -> CreateExcerptInput {
        CreateExcerptInput {
            book_id: "book-1".to_string(),
            locator_json: r#"{"type":"text","chapter":0,"offset":1,"length":4}"#.to_string(),
            content: content.to_string(),
            note: note.map(str::to_string),
        }
    }

    fn list_input(book_id: Option<&str>, limit: Option<u32>) -> ListExcerptsInput {
        ListExcerptsInput {
            book_id: book_id.map(str::to_string),
            tag_id: None,
            query: None,
            limit,
        }
    }

    #[tokio::test]
    async fn creates_lists_updates_and_deletes_excerpt() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);

        let excerpt = service
            .create(input("  一段摘录  ", Some(" 备注 ")))
            .await
            .expect("create");
        assert_eq!(excerpt.content, "一段摘录");
        assert_eq!(excerpt.note.as_deref(), Some("备注"));
        assert_eq!(excerpt.book_title.as_deref(), Some("观澜"));
        assert!(excerpt.tags.is_empty());

        let list = service
            .list(list_input(Some("book-1"), Some(10)))
            .await
            .expect("list");
        assert_eq!(list.len(), 1);

        let updated = service
            .update_note("book-1", &excerpt.id, Some("新备注".to_string()))
            .await
            .expect("update");
        assert_eq!(updated.note.as_deref(), Some("新备注"));

        service.delete("book-1", &excerpt.id).await.expect("delete");
        assert!(service
            .list(list_input(Some("book-1"), None))
            .await
            .expect("list")
            .is_empty());
    }

    #[tokio::test]
    async fn sets_tags_and_filters_excerpts() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);

        let excerpt = service
            .create(input("需要牢记的一句", None))
            .await
            .expect("create");

        let tagged = service
            .set_tags(
                "book-1",
                &excerpt.id,
                vec![
                    " 重点 ".to_string(),
                    "重点".to_string(),
                    "阅读".to_string(),
                    "  ".to_string(),
                ],
            )
            .await
            .expect("set tags");
        assert_eq!(tagged.tags.len(), 2);
        assert_eq!(tagged.tags[0].name, "重点");
        assert_eq!(tagged.tags[1].name, "阅读");

        let tag_id = tagged.tags[0].id.clone();
        let by_tag = service
            .list(ListExcerptsInput {
                book_id: None,
                tag_id: Some(tag_id),
                query: None,
                limit: Some(10),
            })
            .await
            .expect("tag filter");
        assert_eq!(by_tag.len(), 1);
        assert_eq!(by_tag[0].id, excerpt.id);

        let by_query = service
            .list(ListExcerptsInput {
                book_id: None,
                tag_id: None,
                query: Some(" 牢记 ".to_string()),
                limit: Some(10),
            })
            .await
            .expect("query filter");
        assert_eq!(by_query.len(), 1);

        let cleared = service
            .set_tags("book-1", &excerpt.id, Vec::new())
            .await
            .expect("clear tags");
        assert!(cleared.tags.is_empty());

        service
            .set_tags("book-1", &excerpt.id, vec!["删除清理".to_string()])
            .await
            .expect("tag for delete");
        service.delete("book-1", &excerpt.id).await.expect("delete");
        let remaining: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tags")
            .fetch_one(&pool)
            .await
            .expect("count tags");
        assert_eq!(remaining.0, 0);
    }

    #[tokio::test]
    async fn batches_tags_deletes_and_exports() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);
        let first = service
            .create(input("需要牢记的一句", Some("来源备注")))
            .await
            .expect("first");
        let second = service
            .create(input("第二段摘录", None))
            .await
            .expect("second");
        let items = vec![
            ExcerptRef {
                book_id: "book-1".to_string(),
                excerpt_id: first.id.clone(),
            },
            ExcerptRef {
                book_id: "book-1".to_string(),
                excerpt_id: second.id.clone(),
            },
        ];

        let tagged = service
            .add_tags_many(BatchAddTagsInput {
                items: items.clone(),
                tags: vec!["重点".to_string(), "阅读".to_string()],
            })
            .await
            .expect("batch tags");
        assert_eq!(tagged, 2);

        let listed = service
            .list(list_input(Some("book-1"), Some(10)))
            .await
            .expect("list");
        assert!(listed.iter().all(|item| item.tags.len() == 2));

        let dir = std::env::temp_dir().join(format!("ripple-export-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("export dir");
        let markdown_path = dir.join("excerpts.md");
        let markdown = service
            .export(ExportExcerptsInput {
                format: "markdown".to_string(),
                book_id: Some("book-1".to_string()),
                tag_id: None,
                query: None,
                path: markdown_path.to_string_lossy().to_string(),
            })
            .await
            .expect("markdown export");
        assert_eq!(markdown.count, 2);
        let markdown_text = std::fs::read_to_string(&markdown_path).expect("read markdown");
        assert!(markdown_text.contains("# 观澜摘录"));
        assert!(markdown_text.contains("> 需要牢记的一句"));
        assert!(markdown_text.contains("**备注**：来源备注"));
        assert!(markdown_text.contains("**标签**：重点、阅读"));

        let json_path = dir.join("excerpts.json");
        let json = service
            .export(ExportExcerptsInput {
                format: "json".to_string(),
                book_id: None,
                tag_id: None,
                query: Some("第二段".to_string()),
                path: json_path.to_string_lossy().to_string(),
            })
            .await
            .expect("json export");
        assert_eq!(json.count, 1);
        let json_value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&json_path).expect("read json"))
                .expect("parse json");
        assert_eq!(json_value["count"], 1);
        assert_eq!(json_value["excerpts"][0]["content"], "第二段摘录");
        assert_eq!(json_value["excerpts"][0]["tags"][0], "重点");

        let deleted = service
            .delete_many(BatchExcerptInput { items })
            .await
            .expect("batch delete");
        assert_eq!(deleted, 2);
        assert!(service
            .list(list_input(Some("book-1"), Some(10)))
            .await
            .expect("list")
            .is_empty());

        std::fs::remove_dir_all(dir).expect("cleanup export dir");
    }

    #[tokio::test]
    async fn rejects_too_many_or_too_long_tags() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);
        let excerpt = service.create(input("内容", None)).await.expect("create");

        let too_many: Vec<String> = (0..9).map(|index| format!("标签{index}")).collect();
        let error = service
            .set_tags("book-1", &excerpt.id, too_many)
            .await
            .expect_err("too many");
        assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");

        let error = service
            .set_tags("book-1", &excerpt.id, vec!["长".repeat(25)])
            .await
            .expect_err("too long");
        assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");
    }

    #[tokio::test]
    async fn rejects_empty_content_and_bad_locator() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);

        let error = service.create(input("   ", None)).await.expect_err("empty");
        assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");

        let mut value = input("内容", None);
        value.locator_json = "not-json".to_string();
        let error = service.create(value).await.expect_err("locator");
        assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");
    }

    #[tokio::test]
    async fn rejects_missing_book_and_updates_missing_excerpt() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);

        let mut value = input("内容", None);
        value.book_id = "missing".to_string();
        let error = service.create(value).await.expect_err("missing book");
        assert_eq!(error.code(), "EXCERPT_BOOK_NOT_FOUND");

        let error = service
            .update_note("book-1", "missing", Some("备注".to_string()))
            .await
            .expect_err("missing excerpt");
        assert_eq!(error.code(), "EXCERPT_NOT_FOUND");
    }

    #[tokio::test]
    async fn rolls_back_batch_delete_when_citation_cleanup_fails() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);
        let first = service.create(input("第一段", None)).await.expect("first");
        let second = service.create(input("第二段", None)).await.expect("second");

        sqlx::query(
            "INSERT INTO citations
             (id, source_type, source_id, target_type, target_id, locator_json, created_at)
             VALUES ('c1', 'note', 'n1', 'excerpt', ?, NULL, '2026-01-01T00:00:00Z')",
        )
        .bind(&first.id)
        .execute(&pool)
        .await
        .expect("seed citation");

        // 让清理引用的步骤失败，验证前面的软删除与新标签清理会整体回滚。
        sqlx::query(
            "CREATE TRIGGER fail_citation_delete BEFORE DELETE ON citations
             BEGIN
                 SELECT RAISE(ABORT, 'forced citation delete failure');
             END",
        )
        .execute(&pool)
        .await
        .expect("trigger");

        let error = service
            .delete_many(BatchExcerptInput {
                items: vec![
                    ExcerptRef {
                        book_id: "book-1".to_string(),
                        excerpt_id: first.id.clone(),
                    },
                    ExcerptRef {
                        book_id: "book-1".to_string(),
                        excerpt_id: second.id.clone(),
                    },
                ],
            })
            .await
            .expect_err("citation cleanup should fail");
        assert_eq!(error.code(), "SYSTEM_DATABASE_ERROR");

        let visible = service
            .list(list_input(Some("book-1"), Some(10)))
            .await
            .expect("list");
        assert_eq!(visible.len(), 2);
    }
}
