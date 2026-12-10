use tauri::State;

use crate::app::state::AppState;
use crate::application::foreshadows::{
    CreateForeshadowInput, ForeshadowService, UpdateForeshadowInput,
};
use crate::dto::foreshadow::{
    CreateForeshadowInputDto, ForeshadowDto, ListForeshadowsInputDto, UpdateForeshadowInputDto,
};

#[tauri::command]
pub async fn foreshadows_list(
    state: State<'_, AppState>,
    input: ListForeshadowsInputDto,
) -> Result<Vec<ForeshadowDto>, crate::error::AppError> {
    let items = ForeshadowService::new(&state.pool)
        .list(&input.work_id, input.status.as_deref())
        .await?;

    items.into_iter().map(ForeshadowDto::try_from).collect()
}

#[tauri::command]
pub async fn foreshadows_list_deleted(
    state: State<'_, AppState>,
    work_id: String,
) -> Result<Vec<ForeshadowDto>, crate::error::AppError> {
    let items = ForeshadowService::new(&state.pool)
        .list_deleted(&work_id)
        .await?;

    items.into_iter().map(ForeshadowDto::try_from).collect()
}

#[tauri::command]
pub async fn foreshadows_create(
    state: State<'_, AppState>,
    input: CreateForeshadowInputDto,
) -> Result<ForeshadowDto, crate::error::AppError> {
    let foreshadow = ForeshadowService::new(&state.pool)
        .create(CreateForeshadowInput {
            work_id: input.work_id,
            title: input.title,
            description: input.description,
            status: input.status.unwrap_or_default(),
            planted_locator: input.planted_locator,
            recovered_locator: input.recovered_locator,
        })
        .await?;

    ForeshadowDto::try_from(foreshadow)
}

#[tauri::command]
pub async fn foreshadows_update(
    state: State<'_, AppState>,
    input: UpdateForeshadowInputDto,
) -> Result<ForeshadowDto, crate::error::AppError> {
    let foreshadow = ForeshadowService::new(&state.pool)
        .update(UpdateForeshadowInput {
            id: input.id,
            base_revision: input.base_revision,
            title: input.title,
            description: input.description,
            status: input.status,
            planted_locator: input.planted_locator,
            recovered_locator: input.recovered_locator,
        })
        .await?;

    ForeshadowDto::try_from(foreshadow)
}

#[tauri::command]
pub async fn foreshadows_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    ForeshadowService::new(&state.pool).delete(&id).await
}

#[tauri::command]
pub async fn foreshadows_restore(
    state: State<'_, AppState>,
    id: String,
) -> Result<ForeshadowDto, crate::error::AppError> {
    let foreshadow = ForeshadowService::new(&state.pool).restore(&id).await?;
    ForeshadowDto::try_from(foreshadow)
}

#[tauri::command]
pub async fn foreshadows_purge(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    ForeshadowService::new(&state.pool).purge(&id).await
}
