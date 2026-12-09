use sqlx::SqlitePool;

use crate::domain::tag::TagUsage;
use crate::error::AppError;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;

pub const ENTITY_TYPE_EXCERPT: &str = "excerpt";
pub const ENTITY_TYPE_NOTE: &str = "note";
pub const ENTITY_TYPE_CHARACTER: &str = "character";

pub const MAX_TAGS: usize = 8;
pub const MAX_TAG_CHARS: usize = 24;

pub struct TagService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> TagService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, entity_type: Option<String>) -> Result<Vec<TagUsage>, AppError> {
        let entity_type = normalize_entity_type(entity_type)?;
        TagRepository::new(self.pool).list_usage(entity_type).await
    }
}

/// Trims, drops empty names, deduplicates case-insensitively and enforces limits.
///
/// The caller decides the business error code so excerpts and notes keep their
/// own error namespaces.
pub fn normalize_tag_names(tags: Vec<String>) -> Result<Vec<String>, String> {
    let mut normalized: Vec<String> = Vec::new();

    for raw in tags {
        let name = raw.trim();

        if name.is_empty() {
            continue;
        }

        if name.chars().count() > MAX_TAG_CHARS {
            return Err(format!("标签名超过 {MAX_TAG_CHARS} 个字符"));
        }

        if name.chars().any(char::is_control) {
            return Err("标签名包含控制字符".to_string());
        }

        if normalized
            .iter()
            .any(|existing| existing.to_lowercase() == name.to_lowercase())
        {
            continue;
        }

        normalized.push(name.to_string());
    }

    if normalized.len() > MAX_TAGS {
        return Err(format!("最多 {MAX_TAGS} 个标签"));
    }

    Ok(normalized)
}

pub fn normalize_entity_type(entity_type: Option<String>) -> Result<&'static str, AppError> {
    let entity_type = entity_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(ENTITY_TYPE_EXCERPT);

    match entity_type {
        ENTITY_TYPE_EXCERPT => Ok(ENTITY_TYPE_EXCERPT),
        ENTITY_TYPE_NOTE => Ok(ENTITY_TYPE_NOTE),
        ENTITY_TYPE_CHARACTER => Ok(ENTITY_TYPE_CHARACTER),
        _ => Err(AppError::business(
            "TAG_INVALID_ENTITY_TYPE",
            "标签实体类型只支持 excerpt、note 或 character",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_supported_entity_types() {
        assert_eq!(normalize_entity_type(None).expect("default"), "excerpt");
        assert_eq!(
            normalize_entity_type(Some(" note ".to_string())).expect("note"),
            "note"
        );
    }

    #[test]
    fn rejects_unknown_entity_type() {
        let error = normalize_entity_type(Some("book".to_string())).expect_err("invalid");
        assert_eq!(error.code(), "TAG_INVALID_ENTITY_TYPE");
    }

    #[test]
    fn normalizes_tag_names() {
        let tags = normalize_tag_names(vec![
            " 重点 ".to_string(),
            "重点".to_string(),
            "Reading".to_string(),
            "reading".to_string(),
            "  ".to_string(),
        ])
        .expect("tags");

        assert_eq!(tags, vec!["重点".to_string(), "Reading".to_string()]);
    }

    #[test]
    fn rejects_too_many_or_too_long_tag_names() {
        let too_many: Vec<String> = (0..9).map(|index| format!("标签{index}")).collect();
        assert!(normalize_tag_names(too_many).is_err());
        assert!(normalize_tag_names(vec!["长".repeat(25)]).is_err());
    }
}
