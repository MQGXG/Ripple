use chrono::Utc;
use sqlx::SqlitePool;
use std::path::Path;
use uuid::Uuid;

use crate::domain::term_highlight::{ContentColorSettings, TermHighlight};
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::database::repositories::term_highlight_repository::TermHighlightRepository;

pub const TERM_COLORS: [&str; 10] = [
    "cinnabar", "amber", "olive", "jade", "teal", "azure", "indigo", "plum", "gold", "rose",
];

const MAX_TERMS: usize = 30;
const MAX_TERM_CHARS: usize = 50;
const MAX_GROUPS_PER_SCOPE: i64 = 100;
const MAX_ID_CHARS: usize = 64;

pub struct CreateTermHighlightInput {
    pub book_id: Option<String>,
    pub color: String,
    pub terms: Vec<String>,
}

pub struct UpdateTermHighlightInput {
    pub id: String,
    pub book_id: Option<String>,
    pub color: String,
    pub terms: Vec<String>,
}

pub struct TermHighlightExportResult {
    pub count: usize,
    pub path: String,
}

pub struct TermHighlightService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> TermHighlightService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, book_id: Option<String>) -> Result<Vec<TermHighlight>, AppError> {
        let book_id = normalize_book_id(book_id)?;
        let repository = TermHighlightRepository::new(self.pool);

        if let Some(book_id) = book_id.as_deref() {
            ensure_book_exists(self.pool, book_id).await?;
        }

        repository.list(book_id.as_deref()).await
    }

    pub async fn create(&self, input: CreateTermHighlightInput) -> Result<TermHighlight, AppError> {
        let book_id = normalize_book_id(input.book_id)?;

        if let Some(book_id) = book_id.as_deref() {
            ensure_book_exists(self.pool, book_id).await?;
        }

        let color = normalize_color(&input.color)?;
        let terms = normalize_terms(input.terms)?;
        let repository = TermHighlightRepository::new(self.pool);

        if repository.count(book_id.as_deref()).await? >= MAX_GROUPS_PER_SCOPE {
            return Err(invalid(format!("每组上色最多 {MAX_GROUPS_PER_SCOPE} 条")));
        }

        let now = Utc::now().to_rfc3339();
        let highlight = TermHighlight {
            id: Uuid::new_v4().to_string(),
            book_id,
            color,
            terms,
            created_at: now.clone(),
            updated_at: now,
        };

        repository.create(&highlight).await?;

        Ok(highlight)
    }

    pub async fn update(&self, input: UpdateTermHighlightInput) -> Result<TermHighlight, AppError> {
        let id = input.id.trim();

        if id.is_empty() || id.chars().count() > MAX_ID_CHARS {
            return Err(invalid("上色 ID 无效"));
        }

        let repository = TermHighlightRepository::new(self.pool);
        let existing = repository.get(id).await?.ok_or_else(not_found)?;
        let book_id = normalize_book_id(input.book_id)?;

        if let Some(book_id) = book_id.as_deref() {
            ensure_book_exists(self.pool, book_id).await?;
        }

        let color = normalize_color(&input.color)?;
        let terms = normalize_terms(input.terms)?;
        let updated = TermHighlight {
            id: existing.id,
            book_id,
            color,
            terms,
            created_at: existing.created_at,
            updated_at: Utc::now().to_rfc3339(),
        };

        if !repository.update(&updated).await? {
            return Err(not_found());
        }

        Ok(updated)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = id.trim();

        if id.is_empty() || id.chars().count() > MAX_ID_CHARS {
            return Err(invalid("上色 ID 无效"));
        }

        if !TermHighlightRepository::new(self.pool).delete(id).await? {
            return Err(not_found());
        }

        Ok(())
    }

    pub async fn content_color_settings(&self) -> Result<ContentColorSettings, AppError> {
        TermHighlightRepository::new(self.pool)
            .content_color_settings()
            .await
    }

    pub async fn save_content_color_settings(
        &self,
        settings: ContentColorSettings,
    ) -> Result<ContentColorSettings, AppError> {
        let repository = TermHighlightRepository::new(self.pool);
        repository
            .save_content_color_settings(&settings, &Utc::now().to_rfc3339())
            .await?;
        repository.content_color_settings().await
    }

    pub async fn export(&self, path: &str) -> Result<TermHighlightExportResult, AppError> {
        let path = validate_export_path(path)?;
        let groups = TermHighlightRepository::new(self.pool).list_all().await?;
        let items = groups
            .iter()
            .map(|group| {
                serde_json::json!({
                    "bookId": group.book_id,
                    "color": group.color,
                    "terms": group.terms,
                })
            })
            .collect::<Vec<_>>();
        let content = serde_json::to_string_pretty(&serde_json::json!({
            "version": 1,
            "exportedAt": Utc::now().to_rfc3339(),
            "groups": items,
        }))
        .map_err(|_| invalid("生成高亮词导出内容失败"))?;

        std::fs::write(&path, content)
            .map_err(|_| AppError::business("TERM_HIGHLIGHT_EXPORT_FAILED", "写入导出文件失败"))?;

        Ok(TermHighlightExportResult {
            count: groups.len(),
            path: path.to_string_lossy().to_string(),
        })
    }

    pub async fn import(&self, path: &str) -> Result<usize, AppError> {
        let path = validate_import_path(path)?;
        let content = std::fs::read_to_string(&path)
            .map_err(|_| AppError::business("TERM_HIGHLIGHT_IMPORT_FAILED", "读取导入文件失败"))?;
        let value: serde_json::Value = serde_json::from_str(&content).map_err(|_| {
            AppError::business("TERM_HIGHLIGHT_IMPORT_FAILED", "导入文件不是合法 JSON")
        })?;
        let groups = value
            .get("groups")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| invalid("导入文件缺少 groups 数组"))?;
        let repository = TermHighlightRepository::new(self.pool);
        let existing = repository.list_all().await?;
        let mut keys: std::collections::HashSet<String> = existing
            .iter()
            .map(|group| group_key(group.book_id.as_deref(), &group.color, &group.terms))
            .collect();
        let mut imported = 0;

        for item in groups {
            let book_id = item
                .get("bookId")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string);
            let color = item
                .get("color")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| invalid("高亮词缺少 color"))?;
            let terms = item
                .get("terms")
                .and_then(serde_json::Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .ok_or_else(|| invalid("高亮词缺少 terms"))?;
            let normalized_color = normalize_color(color)?;
            let normalized_terms = normalize_terms(terms)?;
            let book_id = normalize_book_id(book_id)?;

            if let Some(book_id) = book_id.as_deref() {
                ensure_book_exists(self.pool, book_id).await?;
            }

            let key = group_key(book_id.as_deref(), &normalized_color, &normalized_terms);

            if !keys.insert(key) {
                continue;
            }

            self.create(CreateTermHighlightInput {
                book_id,
                color: normalized_color,
                terms: normalized_terms,
            })
            .await?;
            imported += 1;
        }

        Ok(imported)
    }
}

fn normalize_book_id(book_id: Option<String>) -> Result<Option<String>, AppError> {
    let Some(book_id) = book_id else {
        return Ok(None);
    };

    let book_id = book_id.trim();

    if book_id.is_empty() {
        return Ok(None);
    }

    if book_id.chars().count() > MAX_ID_CHARS {
        return Err(invalid("书籍 ID 过长"));
    }

    Ok(Some(book_id.to_string()))
}

async fn ensure_book_exists(pool: &SqlitePool, book_id: &str) -> Result<(), AppError> {
    if BookRepository::new(pool).get(book_id).await?.is_none() {
        return Err(AppError::business(
            "TERM_HIGHLIGHT_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
    }

    Ok(())
}

fn normalize_color(color: &str) -> Result<String, AppError> {
    let color = color.trim().to_lowercase();

    if !TERM_COLORS.contains(&color.as_str()) {
        return Err(invalid("不支持的上色颜色"));
    }

    Ok(color)
}

fn normalize_terms(terms: Vec<String>) -> Result<Vec<String>, AppError> {
    let mut normalized: Vec<String> = Vec::new();

    for raw in terms {
        let term = raw.trim();

        if term.is_empty() {
            continue;
        }

        if term.chars().count() > MAX_TERM_CHARS {
            return Err(invalid(format!("单个术语不能超过 {MAX_TERM_CHARS} 个字符")));
        }

        if !normalized
            .iter()
            .any(|existing| existing.to_lowercase() == term.to_lowercase())
        {
            normalized.push(term.to_string());
        }
    }

    if normalized.is_empty() {
        return Err(invalid("至少需要一个术语"));
    }

    if normalized.len() > MAX_TERMS {
        return Err(invalid(format!("每组最多 {MAX_TERMS} 个术语")));
    }

    Ok(normalized)
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("TERM_HIGHLIGHT_INVALID_INPUT", message)
}

fn validate_export_path(path: &str) -> Result<std::path::PathBuf, AppError> {
    let path = path.trim();

    if path.is_empty() || path.chars().count() > 4_096 {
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

    Ok(target.to_path_buf())
}

fn validate_import_path(path: &str) -> Result<std::path::PathBuf, AppError> {
    let path = path.trim();

    if path.is_empty() || path.chars().count() > 4_096 {
        return Err(invalid("导入路径为空或过长"));
    }

    let target = Path::new(path);

    if !target.is_file() {
        return Err(AppError::business(
            "TERM_HIGHLIGHT_IMPORT_FAILED",
            "导入文件不存在",
        ));
    }

    Ok(target.to_path_buf())
}

fn group_key(book_id: Option<&str>, color: &str, terms: &[String]) -> String {
    let mut terms = terms
        .iter()
        .map(|term| term.to_lowercase())
        .collect::<Vec<_>>();
    terms.sort();

    format!(
        "{}|{}|{}",
        book_id.unwrap_or("global"),
        color,
        terms.join("\u{1}")
    )
}

fn not_found() -> AppError {
    AppError::business("TERM_HIGHLIGHT_NOT_FOUND", "上色分组不存在")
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

    fn input(book_id: Option<&str>, color: &str, terms: &[&str]) -> CreateTermHighlightInput {
        CreateTermHighlightInput {
            book_id: book_id.map(str::to_string),
            color: color.to_string(),
            terms: terms.iter().map(|term| term.to_string()).collect(),
        }
    }

    #[tokio::test]
    async fn creates_lists_updates_and_deletes_groups() {
        let pool = test_pool().await;
        let service = TermHighlightService::new(&pool);

        let global = service
            .create(input(None, "cinnabar", &["路明非", " 路明非 ", "楚子航"]))
            .await
            .expect("global");
        assert_eq!(global.terms, vec!["路明非", "楚子航"]);
        assert_eq!(global.book_id, None);

        let book = service
            .create(input(Some("book-1"), "azure", &["卡塞尔学院"]))
            .await
            .expect("book");
        assert_eq!(book.book_id.as_deref(), Some("book-1"));

        let global_list = service.list(None).await.expect("global list");
        assert_eq!(global_list.len(), 1);

        let book_list = service
            .list(Some("book-1".to_string()))
            .await
            .expect("book list");
        assert_eq!(book_list.len(), 2);

        let updated = service
            .update(UpdateTermHighlightInput {
                id: book.id.clone(),
                book_id: Some("book-1".to_string()),
                color: "plum".to_string(),
                terms: vec!["卡塞尔学院".to_string(), "狮心会".to_string()],
            })
            .await
            .expect("update");
        assert_eq!(updated.color, "plum");
        assert_eq!(updated.terms.len(), 2);

        service.delete(&global.id).await.expect("delete");
        assert_eq!(
            service
                .list(Some("book-1".to_string()))
                .await
                .expect("list")
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn saves_and_reads_content_color_settings() {
        let pool = test_pool().await;
        let service = TermHighlightService::new(&pool);

        let defaults = service.content_color_settings().await.expect("defaults");
        assert!(!defaults.enabled);
        assert!(defaults.quote);
        assert!(defaults.marker);

        let saved = service
            .save_content_color_settings(ContentColorSettings {
                enabled: true,
                quote: true,
                bracket: false,
                punctuation: true,
                number: false,
                english: true,
                marker: false,
                quote_color: "cinnabar".to_string(),
                bracket_color: "azure".to_string(),
                punctuation_color: "teal".to_string(),
                number_color: "amber".to_string(),
                english_color: "indigo".to_string(),
                marker_color: "plum".to_string(),
            })
            .await
            .expect("save");
        assert!(saved.enabled);
        assert!(!saved.bracket);
        assert!(!saved.number);
        assert!(!saved.marker);

        let loaded = service.content_color_settings().await.expect("loaded");
        assert_eq!(loaded, saved);
    }

    #[tokio::test]
    async fn exports_and_imports_groups() {
        let pool = test_pool().await;
        let service = TermHighlightService::new(&pool);

        service
            .create(input(None, "cinnabar", &["路明非"]))
            .await
            .expect("global");
        service
            .create(input(Some("book-1"), "azure", &["卡塞尔学院"]))
            .await
            .expect("book");

        let dir = std::env::temp_dir().join(format!("ripple-term-export-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("terms.json");
        let path_string = path.to_string_lossy().to_string();

        let exported = service.export(&path_string).await.expect("export");
        assert_eq!(exported.count, 2);

        let all = service
            .list(Some("book-1".to_string()))
            .await
            .expect("list");
        for group in all {
            service.delete(&group.id).await.expect("delete");
        }
        assert!(service
            .list(Some("book-1".to_string()))
            .await
            .expect("empty")
            .is_empty());

        let imported = service.import(&path_string).await.expect("import");
        assert_eq!(imported, 2);
        assert_eq!(
            service
                .list(Some("book-1".to_string()))
                .await
                .expect("list")
                .len(),
            2
        );

        let duplicate = service.import(&path_string).await.expect("import again");
        assert_eq!(duplicate, 0);

        std::fs::remove_dir_all(dir).expect("cleanup");
    }

    #[tokio::test]
    async fn rejects_invalid_color_terms_and_books() {
        let pool = test_pool().await;
        let service = TermHighlightService::new(&pool);

        let error = service
            .create(input(None, "neon", &["路明非"]))
            .await
            .expect_err("color");
        assert_eq!(error.code(), "TERM_HIGHLIGHT_INVALID_INPUT");

        let error = service
            .create(input(None, "jade", &["  ", ""]))
            .await
            .expect_err("empty terms");
        assert_eq!(error.code(), "TERM_HIGHLIGHT_INVALID_INPUT");

        let too_many = (0..31)
            .map(|index| format!("词{index}"))
            .collect::<Vec<_>>();
        let error = service
            .create(CreateTermHighlightInput {
                book_id: None,
                color: "jade".to_string(),
                terms: too_many,
            })
            .await
            .expect_err("too many");
        assert_eq!(error.code(), "TERM_HIGHLIGHT_INVALID_INPUT");

        let error = service
            .create(input(Some("missing"), "jade", &["路明非"]))
            .await
            .expect_err("missing book");
        assert_eq!(error.code(), "TERM_HIGHLIGHT_BOOK_NOT_FOUND");
    }
}
