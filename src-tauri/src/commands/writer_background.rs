use tauri::State;

use crate::app::state::AppState;
use crate::application::writer_background::WriterBackgroundService;
use crate::domain::writer_background::WriterBackgroundSide;
use crate::dto::writer_background::{
    WriterBackgroundDto, WriterBackgroundImageInputDto, WriterBackgroundSideInputDto,
};
use crate::error::AppError;

fn parse_side(value: &str) -> Result<WriterBackgroundSide, AppError> {
    WriterBackgroundSide::parse(value)
        .ok_or_else(|| AppError::business("WRITER_BACKGROUND_INVALID", "背景图侧别无效"))
}

#[tauri::command]
pub async fn writer_background_get(
    state: State<'_, AppState>,
) -> Result<WriterBackgroundDto, AppError> {
    WriterBackgroundService::new(&state.pool, &state.storage)
        .get()
        .await
        .map(WriterBackgroundDto::from)
}

#[tauri::command]
pub async fn writer_background_save(
    state: State<'_, AppState>,
    settings: WriterBackgroundDto,
) -> Result<WriterBackgroundDto, AppError> {
    WriterBackgroundService::new(&state.pool, &state.storage)
        .save(settings.into())
        .await
        .map(WriterBackgroundDto::from)
}

#[tauri::command]
pub async fn writer_background_set_image(
    state: State<'_, AppState>,
    input: WriterBackgroundImageInputDto,
) -> Result<WriterBackgroundDto, AppError> {
    let side = parse_side(&input.side)?;
    WriterBackgroundService::new(&state.pool, &state.storage)
        .set_image(side, &input.path)
        .await
        .map(WriterBackgroundDto::from)
}

#[tauri::command]
pub async fn writer_background_clear_image(
    state: State<'_, AppState>,
    input: WriterBackgroundSideInputDto,
) -> Result<WriterBackgroundDto, AppError> {
    let side = parse_side(&input.side)?;
    WriterBackgroundService::new(&state.pool, &state.storage)
        .clear_image(side)
        .await
        .map(WriterBackgroundDto::from)
}

#[tauri::command]
pub async fn writer_background_reset(
    state: State<'_, AppState>,
) -> Result<WriterBackgroundDto, AppError> {
    WriterBackgroundService::new(&state.pool, &state.storage)
        .reset()
        .await
        .map(WriterBackgroundDto::from)
}
