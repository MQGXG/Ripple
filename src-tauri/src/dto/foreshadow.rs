use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::foreshadow::Foreshadow;
use crate::error::AppError;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForeshadowDto {
    pub id: String,
    pub work_id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub planted_locator: Option<Value>,
    pub recovered_locator: Option<Value>,
    pub sort_order: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl TryFrom<Foreshadow> for ForeshadowDto {
    type Error = AppError;

    fn try_from(foreshadow: Foreshadow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: foreshadow.id,
            work_id: foreshadow.work_id,
            title: foreshadow.title,
            description: foreshadow.description,
            status: foreshadow.status.as_str().to_string(),
            planted_locator: parse_locator(foreshadow.planted_locator_json.as_deref())?,
            recovered_locator: parse_locator(foreshadow.recovered_locator_json.as_deref())?,
            sort_order: foreshadow.sort_order,
            revision: foreshadow.revision,
            created_at: foreshadow.created_at,
            updated_at: foreshadow.updated_at,
            deleted_at: foreshadow.deleted_at,
        })
    }
}

fn parse_locator(raw: Option<&str>) -> Result<Option<Value>, AppError> {
    raw.map(|value| {
        serde_json::from_str(value)
            .map_err(|_| AppError::business("FORESHADOW_INVALID_INPUT", "伏笔位置已损坏，无法读取"))
    })
    .transpose()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListForeshadowsInputDto {
    pub work_id: String,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateForeshadowInputDto {
    pub work_id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub planted_locator: Option<Value>,
    #[serde(default)]
    pub recovered_locator: Option<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateForeshadowInputDto {
    pub id: String,
    pub base_revision: i64,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub status: String,
    #[serde(default)]
    pub planted_locator: Option<Value>,
    #[serde(default)]
    pub recovered_locator: Option<Value>,
}
