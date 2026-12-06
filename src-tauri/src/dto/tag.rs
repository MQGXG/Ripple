use serde::Serialize;

use crate::domain::tag::{Tag, TagUsage};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagDto {
    pub id: String,
    pub name: String,
    pub created_at: String,
}

impl From<Tag> for TagDto {
    fn from(tag: Tag) -> Self {
        Self {
            id: tag.id,
            name: tag.name,
            created_at: tag.created_at,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagUsageDto {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub excerpt_count: i64,
}

impl From<TagUsage> for TagUsageDto {
    fn from(usage: TagUsage) -> Self {
        Self {
            id: usage.tag.id,
            name: usage.tag.name,
            created_at: usage.tag.created_at,
            excerpt_count: usage.excerpt_count,
        }
    }
}
