use serde::Serialize;

use crate::domain::character_appearance::{CharacterAppearance, CharacterAppearanceOverview};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterAppearanceOverviewDto {
    pub character_id: String,
    pub document_count: i64,
    pub total_count: i64,
}

impl From<CharacterAppearanceOverview> for CharacterAppearanceOverviewDto {
    fn from(value: CharacterAppearanceOverview) -> Self {
        Self {
            character_id: value.character_id,
            document_count: value.document_count,
            total_count: value.total_count,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterAppearanceDto {
    pub document_id: String,
    pub document_title: String,
    pub occurrence_count: i64,
    pub first_offset: Option<i64>,
}

impl From<CharacterAppearance> for CharacterAppearanceDto {
    fn from(value: CharacterAppearance) -> Self {
        Self {
            document_id: value.document_id,
            document_title: value.document_title,
            occurrence_count: value.occurrence_count,
            first_offset: value.first_offset,
        }
    }
}
