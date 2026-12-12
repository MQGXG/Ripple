use tauri::State;

use crate::app::state::AppState;
use crate::application::appearance::AppearanceBackgroundService;
use crate::dto::appearance::AppearanceBackgroundDto;
use crate::error::AppError;

#[tauri::command]
pub async fn appearance_background_set_image(
    state: State<'_, AppState>,
    path: String,
) -> Result<AppearanceBackgroundDto, AppError> {
    AppearanceBackgroundService::new(&state.pool, &state.storage)
        .set_image(&path)
        .await
        .map(AppearanceBackgroundDto::from)
}

#[tauri::command]
pub async fn appearance_background_clear_image(
    state: State<'_, AppState>,
) -> Result<AppearanceBackgroundDto, AppError> {
    AppearanceBackgroundService::new(&state.pool, &state.storage)
        .clear_image()
        .await
        .map(AppearanceBackgroundDto::from)
}
