use tauri::State;

use crate::app::state::AppState;
use crate::application::character_appearances::CharacterAppearanceService;
use crate::application::characters::{
    CharacterAliasInput, CharacterAttributeInput, CharacterService, CreateCharacterInput,
    ReorderCharacterGroupsInput, ReorderCharactersInput, UpdateCharacterInput,
};
use crate::dto::character::{
    CharacterAliasDto, CharacterAttributeDto, CharacterDetailDto, CharacterGroupDto,
    CharacterSummaryDto, CreateCharacterGroupInputDto, CreateCharacterInputDto,
    ListCharactersInputDto, RenameCharacterGroupInputDto, ReorderCharacterGroupsInputDto,
    ReorderCharactersInputDto, UpdateCharacterInputDto,
};
use crate::dto::character_appearance::{CharacterAppearanceDto, CharacterAppearanceOverviewDto};

#[tauri::command]
pub async fn character_groups_list(
    state: State<'_, AppState>,
    work_id: String,
) -> Result<Vec<CharacterGroupDto>, crate::error::AppError> {
    let groups = CharacterService::new(&state.pool)
        .list_groups(&work_id)
        .await?;
    Ok(groups.into_iter().map(CharacterGroupDto::from).collect())
}

#[tauri::command]
pub async fn character_groups_create(
    state: State<'_, AppState>,
    input: CreateCharacterGroupInputDto,
) -> Result<CharacterGroupDto, crate::error::AppError> {
    let group = CharacterService::new(&state.pool)
        .create_group(&input.work_id, &input.name)
        .await?;

    Ok(CharacterGroupDto::from(group))
}

#[tauri::command]
pub async fn character_groups_rename(
    state: State<'_, AppState>,
    input: RenameCharacterGroupInputDto,
) -> Result<CharacterGroupDto, crate::error::AppError> {
    let group = CharacterService::new(&state.pool)
        .rename_group(&input.id, &input.name)
        .await?;

    Ok(CharacterGroupDto::from(group))
}

#[tauri::command]
pub async fn character_groups_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    CharacterService::new(&state.pool).delete_group(&id).await
}

#[tauri::command]
pub async fn character_groups_reorder(
    state: State<'_, AppState>,
    input: ReorderCharacterGroupsInputDto,
) -> Result<(), crate::error::AppError> {
    CharacterService::new(&state.pool)
        .reorder_groups(ReorderCharacterGroupsInput {
            work_id: input.work_id,
            ordered_ids: input.ordered_ids,
        })
        .await
}

#[tauri::command]
pub async fn characters_list(
    state: State<'_, AppState>,
    input: ListCharactersInputDto,
) -> Result<Vec<CharacterSummaryDto>, crate::error::AppError> {
    let items = CharacterService::new(&state.pool)
        .list(&input.work_id, input.status)
        .await?;

    items
        .into_iter()
        .map(CharacterSummaryDto::try_from)
        .collect()
}

#[tauri::command]
pub async fn characters_get(
    state: State<'_, AppState>,
    id: String,
) -> Result<CharacterDetailDto, crate::error::AppError> {
    let character = CharacterService::new(&state.pool).get(&id).await?;
    CharacterDetailDto::try_from(character)
}

#[tauri::command]
pub async fn characters_create(
    state: State<'_, AppState>,
    input: CreateCharacterInputDto,
) -> Result<CharacterDetailDto, crate::error::AppError> {
    let character = CharacterService::new(&state.pool)
        .create(CreateCharacterInput {
            work_id: input.work_id,
            group_id: input.group_id,
            name: input.name,
            tagline: input.tagline,
            aliases: to_alias_inputs(input.aliases),
            intro_json: input.intro_json,
            attributes: to_attribute_inputs(input.attributes),
            profile_document_id: input.profile_document_id,
            color: input.color,
            tags: input.tags,
        })
        .await?;

    CharacterDetailDto::try_from(character)
}

#[tauri::command]
pub async fn characters_update(
    state: State<'_, AppState>,
    input: UpdateCharacterInputDto,
) -> Result<CharacterDetailDto, crate::error::AppError> {
    let character = CharacterService::new(&state.pool)
        .update(UpdateCharacterInput {
            id: input.id,
            base_revision: input.base_revision,
            group_id: input.group_id,
            name: input.name,
            tagline: input.tagline,
            aliases: to_alias_inputs(input.aliases),
            intro_json: input.intro_json,
            attributes: to_attribute_inputs(input.attributes),
            profile_document_id: input.profile_document_id,
            color: input.color,
            tags: input.tags,
        })
        .await?;

    CharacterDetailDto::try_from(character)
}

#[tauri::command]
pub async fn characters_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    CharacterService::new(&state.pool).delete(&id).await
}

#[tauri::command]
pub async fn characters_restore(
    state: State<'_, AppState>,
    id: String,
) -> Result<CharacterDetailDto, crate::error::AppError> {
    let character = CharacterService::new(&state.pool).restore(&id).await?;
    CharacterDetailDto::try_from(character)
}

#[tauri::command]
pub async fn characters_purge(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    CharacterService::new(&state.pool).purge(&id).await
}

#[tauri::command]
pub async fn characters_reorder(
    state: State<'_, AppState>,
    input: ReorderCharactersInputDto,
) -> Result<(), crate::error::AppError> {
    CharacterService::new(&state.pool)
        .reorder(ReorderCharactersInput {
            work_id: input.work_id,
            group_id: input.group_id,
            ordered_ids: input.ordered_ids,
        })
        .await
}

#[tauri::command]
pub async fn characters_scan_appearances(
    state: State<'_, AppState>,
    work_id: String,
) -> Result<Vec<CharacterAppearanceOverviewDto>, crate::error::AppError> {
    let overview = CharacterAppearanceService::new(&state.pool)
        .scan(&work_id)
        .await?;

    Ok(overview
        .into_iter()
        .map(CharacterAppearanceOverviewDto::from)
        .collect())
}

#[tauri::command]
pub async fn characters_appearances_overview(
    state: State<'_, AppState>,
    work_id: String,
) -> Result<Vec<CharacterAppearanceOverviewDto>, crate::error::AppError> {
    let overview = CharacterAppearanceService::new(&state.pool)
        .overview(&work_id)
        .await?;

    Ok(overview
        .into_iter()
        .map(CharacterAppearanceOverviewDto::from)
        .collect())
}

#[tauri::command]
pub async fn characters_appearances(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<CharacterAppearanceDto>, crate::error::AppError> {
    let appearances = CharacterAppearanceService::new(&state.pool)
        .list_for_character(&id)
        .await?;

    Ok(appearances
        .into_iter()
        .map(CharacterAppearanceDto::from)
        .collect())
}

fn to_alias_inputs(aliases: Vec<CharacterAliasDto>) -> Vec<CharacterAliasInput> {
    aliases
        .into_iter()
        .map(|alias| CharacterAliasInput {
            name: alias.name,
            recognize: alias.recognize,
        })
        .collect()
}

fn to_attribute_inputs(attributes: Vec<CharacterAttributeDto>) -> Vec<CharacterAttributeInput> {
    attributes
        .into_iter()
        .map(|attribute| CharacterAttributeInput {
            key: attribute.key,
            value: attribute.value,
        })
        .collect()
}
