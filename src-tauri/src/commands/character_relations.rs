use tauri::State;

use crate::app::state::AppState;
use crate::application::character_relations::{
    CharacterRelationService, CreateCharacterRelationInput, UpdateCharacterRelationInput,
};
use crate::dto::character_relation::{
    CharacterRelationDto, CreateCharacterRelationInputDto, UpdateCharacterRelationInputDto,
};

#[tauri::command]
pub async fn character_relations_list(
    state: State<'_, AppState>,
    work_id: String,
) -> Result<Vec<CharacterRelationDto>, crate::error::AppError> {
    let relations = CharacterRelationService::new(&state.pool)
        .list(&work_id)
        .await?;

    Ok(relations
        .into_iter()
        .map(CharacterRelationDto::from)
        .collect())
}

#[tauri::command]
pub async fn character_relations_create(
    state: State<'_, AppState>,
    input: CreateCharacterRelationInputDto,
) -> Result<CharacterRelationDto, crate::error::AppError> {
    let relation = CharacterRelationService::new(&state.pool)
        .create(CreateCharacterRelationInput {
            work_id: input.work_id,
            from_character_id: input.from_character_id,
            to_character_id: input.to_character_id,
            from_label: input.from_label,
            to_label: input.to_label,
            description: input.description,
        })
        .await?;

    Ok(CharacterRelationDto::from(relation))
}

#[tauri::command]
pub async fn character_relations_update(
    state: State<'_, AppState>,
    input: UpdateCharacterRelationInputDto,
) -> Result<CharacterRelationDto, crate::error::AppError> {
    let relation = CharacterRelationService::new(&state.pool)
        .update(UpdateCharacterRelationInput {
            id: input.id,
            from_label: input.from_label,
            to_label: input.to_label,
            description: input.description,
        })
        .await?;

    Ok(CharacterRelationDto::from(relation))
}

#[tauri::command]
pub async fn character_relations_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    CharacterRelationService::new(&state.pool).delete(&id).await
}
