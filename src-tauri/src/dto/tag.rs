use serde::{Deserialize, Serialize};

use crate::domain::tag::{Tag, TagUsage};

#[derive(Serialize, Deserialize)]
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

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagUsageDto {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub count: i64,
}

impl From<TagUsage> for TagUsageDto {
    fn from(usage: TagUsage) -> Self {
        Self {
            id: usage.tag.id,
            name: usage.tag.name,
            created_at: usage.tag.created_at,
            count: usage.count,
        }
    }
}
