use serde::Serialize;
use tauri::State;

use crate::app::state::AppState;
use crate::error::AppError;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

#[tauri::command]
pub fn system_get_app_info() -> AppInfo {
    AppInfo {
        name: "Ripple".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    pub database_path: String,
    pub database_size_bytes: u64,
}

#[tauri::command]
pub fn system_get_storage_info(state: State<'_, AppState>) -> Result<StorageInfo, AppError> {
    let size = std::fs::metadata(&state.db_path)
        .map(|metadata| metadata.len())
        .unwrap_or(0);

    Ok(StorageInfo {
        database_path: state.db_path.to_string_lossy().into_owned(),
        database_size_bytes: size,
    })
}
