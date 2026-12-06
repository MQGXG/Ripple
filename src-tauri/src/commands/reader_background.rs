use tauri::State;

use crate::app::state::AppState;
use crate::application::reader_background::ReaderBackgroundService;
use crate::dto::reader_background::{
    ReaderBackgroundDto, ReaderBackgroundImageInputDto, ReaderBackgroundUpdateDto,
};
use crate::error::AppError;

#[tauri::command]
pub async fn reader_background_get(
    state: State<'_, AppState>,
) -> Result<ReaderBackgroundDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .load()
        .await
        .map(ReaderBackgroundDto::from)
}

#[tauri::command]
pub async fn reader_background_save(
    state: State<'_, AppState>,
    settings: ReaderBackgroundUpdateDto,
) -> Result<ReaderBackgroundDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .save(settings.into())
        .await
        .map(ReaderBackgroundDto::from)
}

#[tauri::command]
pub async fn reader_background_set_image(
    state: State<'_, AppState>,
    input: ReaderBackgroundImageInputDto,
) -> Result<ReaderBackgroundDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .set_image(&input.path)
        .await
        .map(ReaderBackgroundDto::from)
}

#[tauri::command]
pub async fn reader_background_clear(
    state: State<'_, AppState>,
) -> Result<ReaderBackgroundDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .clear()
        .await
        .map(ReaderBackgroundDto::from)
}
