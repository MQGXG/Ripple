use tauri::State;

use crate::app::state::AppState;
use crate::application::reader_background::ReaderBackgroundService;
use crate::dto::reader_background::{
    ReaderBackgroundDto, ReaderBackgroundImageInputDto, ReaderBackgroundSideInputDto,
    ReaderBackgroundStateDto,
};
use crate::error::AppError;

#[tauri::command]
pub async fn reader_background_get(
    state: State<'_, AppState>,
    book_id: Option<String>,
) -> Result<ReaderBackgroundStateDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .state(book_id.as_deref())
        .await
        .map(ReaderBackgroundStateDto::from)
}

#[tauri::command]
pub async fn reader_background_save(
    state: State<'_, AppState>,
    book_id: Option<String>,
    settings: ReaderBackgroundDto,
) -> Result<ReaderBackgroundStateDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .save(book_id.as_deref(), settings.into())
        .await
        .map(ReaderBackgroundStateDto::from)
}

#[tauri::command]
pub async fn reader_background_set_image(
    state: State<'_, AppState>,
    input: ReaderBackgroundImageInputDto,
) -> Result<ReaderBackgroundStateDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .set_image(input.book_id.as_deref(), &input.side, &input.path)
        .await
        .map(ReaderBackgroundStateDto::from)
}

#[tauri::command]
pub async fn reader_background_clear_image(
    state: State<'_, AppState>,
    input: ReaderBackgroundSideInputDto,
) -> Result<ReaderBackgroundStateDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .clear_image(input.book_id.as_deref(), &input.side)
        .await
        .map(ReaderBackgroundStateDto::from)
}

#[tauri::command]
pub async fn reader_background_reset(
    state: State<'_, AppState>,
    book_id: Option<String>,
) -> Result<ReaderBackgroundStateDto, AppError> {
    ReaderBackgroundService::new(&state.pool, &state.storage)
        .reset(book_id.as_deref())
        .await
        .map(ReaderBackgroundStateDto::from)
}
