use tauri::State;

use crate::app::state::AppState;
use crate::application::settings::SettingsService;
use crate::dto::settings::SettingsValuesDto;
use crate::error::AppError;

#[tauri::command]
pub async fn settings_get_all(state: State<'_, AppState>) -> Result<SettingsValuesDto, AppError> {
    let values = SettingsService::new(&state.pool).get_all().await?;

    Ok(SettingsValuesDto::from(values))
}

#[tauri::command]
pub async fn settings_set(
    state: State<'_, AppState>,
    key: String,
    value_json: String,
) -> Result<(), AppError> {
    SettingsService::new(&state.pool)
        .set(&key, &value_json)
        .await
}
