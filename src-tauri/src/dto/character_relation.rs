use serde::{Deserialize, Serialize};

use crate::domain::character_relation::CharacterRelation;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterRelationDto {
    pub id: String,
    pub work_id: String,
    pub from_character_id: String,
    pub to_character_id: String,
    pub from_name: String,
    pub to_name: String,
    pub label: String,
    pub description: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl From<CharacterRelation> for CharacterRelationDto {
    fn from(value: CharacterRelation) -> Self {
        Self {
            id: value.id,
            work_id: value.work_id,
            from_character_id: value.from_character_id,
            to_character_id: value.to_character_id,
            from_name: value.from_name,
            to_name: value.to_name,
            label: value.label,
            description: value.description,
            sort_order: value.sort_order,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCharacterRelationInputDto {
    pub work_id: String,
    pub from_character_id: String,
    pub to_character_id: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCharacterRelationInputDto {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
}
