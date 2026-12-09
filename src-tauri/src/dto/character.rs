use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::character::{
    parse_aliases_json, parse_attributes_json, Character, CharacterGroup, CharacterSummary,
};
use crate::dto::tag::TagDto;
use crate::error::AppError;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CharacterAliasDto {
    pub name: String,
    pub recognize: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CharacterAttributeDto {
    pub key: String,
    pub value: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterGroupDto {
    pub id: String,
    pub work_id: String,
    pub name: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl From<CharacterGroup> for CharacterGroupDto {
    fn from(group: CharacterGroup) -> Self {
        Self {
            id: group.id,
            work_id: group.work_id,
            name: group.name,
            sort_order: group.sort_order,
            created_at: group.created_at,
            updated_at: group.updated_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterSummaryDto {
    pub id: String,
    pub work_id: String,
    pub group_id: Option<String>,
    pub name: String,
    pub tagline: String,
    pub aliases: Vec<CharacterAliasDto>,
    pub intro_preview: String,
    pub profile_document_id: Option<String>,
    pub color: String,
    pub sort_order: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub tags: Vec<TagDto>,
}

impl TryFrom<CharacterSummary> for CharacterSummaryDto {
    type Error = AppError;

    fn try_from(summary: CharacterSummary) -> Result<Self, Self::Error> {
        Ok(Self {
            id: summary.id,
            work_id: summary.work_id,
            group_id: summary.group_id,
            name: summary.name,
            tagline: summary.tagline,
            aliases: parse_aliases(&summary.aliases_json)?,
            intro_preview: summary.intro_preview,
            profile_document_id: summary.profile_document_id,
            color: summary.color,
            sort_order: summary.sort_order,
            revision: summary.revision,
            created_at: summary.created_at,
            updated_at: summary.updated_at,
            deleted_at: summary.deleted_at,
            tags: summary.tags.into_iter().map(TagDto::from).collect(),
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterDetailDto {
    pub id: String,
    pub work_id: String,
    pub group_id: Option<String>,
    pub name: String,
    pub tagline: String,
    pub aliases: Vec<CharacterAliasDto>,
    pub intro_json: Value,
    pub intro_text: String,
    pub attributes: Vec<CharacterAttributeDto>,
    pub profile_document_id: Option<String>,
    pub color: String,
    pub sort_order: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub tags: Vec<TagDto>,
}

impl TryFrom<Character> for CharacterDetailDto {
    type Error = AppError;

    fn try_from(character: Character) -> Result<Self, Self::Error> {
        let intro_json = serde_json::from_str(&character.intro_json).map_err(|_| {
            AppError::business("CHARACTER_INVALID_INPUT", "角色简介已损坏，无法读取")
        })?;
        let attributes = parse_attributes_json(&character.attributes_json).map_err(|_| {
            AppError::business("CHARACTER_INVALID_INPUT", "角色自定义属性已损坏，无法读取")
        })?;

        Ok(Self {
            id: character.id,
            work_id: character.work_id,
            group_id: character.group_id,
            name: character.name,
            tagline: character.tagline,
            aliases: parse_aliases(&character.aliases_json)?,
            intro_json,
            intro_text: character.intro_text,
            attributes: attributes
                .into_iter()
                .map(|attribute| CharacterAttributeDto {
                    key: attribute.key,
                    value: attribute.value,
                })
                .collect(),
            profile_document_id: character.profile_document_id,
            color: character.color,
            sort_order: character.sort_order,
            revision: character.revision,
            created_at: character.created_at,
            updated_at: character.updated_at,
            deleted_at: character.deleted_at,
            tags: character.tags.into_iter().map(TagDto::from).collect(),
        })
    }
}

fn parse_aliases(raw: &str) -> Result<Vec<CharacterAliasDto>, AppError> {
    parse_aliases_json(raw)
        .map(|aliases| {
            aliases
                .into_iter()
                .map(|alias| CharacterAliasDto {
                    name: alias.name,
                    recognize: alias.recognize,
                })
                .collect()
        })
        .map_err(|_| AppError::business("CHARACTER_INVALID_INPUT", "角色别名已损坏，无法读取"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListCharactersInputDto {
    pub work_id: String,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCharacterInputDto {
    pub work_id: String,
    #[serde(default)]
    pub group_id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub tagline: String,
    #[serde(default)]
    pub aliases: Vec<CharacterAliasDto>,
    #[serde(default)]
    pub intro_json: Option<Value>,
    #[serde(default)]
    pub attributes: Vec<CharacterAttributeDto>,
    #[serde(default)]
    pub profile_document_id: Option<String>,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCharacterInputDto {
    pub id: String,
    pub base_revision: i64,
    #[serde(default)]
    pub group_id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub tagline: String,
    #[serde(default)]
    pub aliases: Vec<CharacterAliasDto>,
    #[serde(default)]
    pub intro_json: Option<Value>,
    #[serde(default)]
    pub attributes: Vec<CharacterAttributeDto>,
    #[serde(default)]
    pub profile_document_id: Option<String>,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCharacterGroupInputDto {
    pub work_id: String,
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameCharacterGroupInputDto {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReorderCharactersInputDto {
    pub work_id: String,
    #[serde(default)]
    pub group_id: Option<String>,
    pub ordered_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReorderCharacterGroupsInputDto {
    pub work_id: String,
    pub ordered_ids: Vec<String>,
}
