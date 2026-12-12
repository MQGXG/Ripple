use tauri::State;

use crate::app::state::AppState;
use crate::application::storage_migration::StorageMigrationService;
use crate::application::system::SystemService;
use crate::application::system_migration::SystemMigrationService;
use crate::dto::app::AppInfoDto;
use crate::dto::system::{LibraryMigrationDto, StorageInfoDto, SystemMigrationDto};
use crate::error::AppError;

#[tauri::command]
pub fn system_get_app_info() -> AppInfoDto {
    AppInfoDto {
        name: "Ripple".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[tauri::command]
pub async fn system_get_storage_info(
    state: State<'_, AppState>,
) -> Result<StorageInfoDto, AppError> {
    let snapshot = SystemService::new(&state.pool, &state.storage, &state.db_path)
        .storage_snapshot()
        .await?;

    Ok(StorageInfoDto::from(snapshot))
}

#[tauri::command]
pub async fn system_open_storage_location(
    state: State<'_, AppState>,
    location: String,
) -> Result<(), AppError> {
    SystemService::new(&state.pool, &state.storage, &state.db_path).open_storage_location(&location)
}

#[tauri::command]
pub async fn storage_migrate_library(
    state: State<'_, AppState>,
    target_path: String,
    remove_source: bool,
) -> Result<LibraryMigrationDto, AppError> {
    let summary =
        StorageMigrationService::new(&state.storage).migrate(&target_path, remove_source)?;

    Ok(LibraryMigrationDto::from(summary))
}

#[tauri::command]
pub async fn storage_migrate_system(
    state: State<'_, AppState>,
    target_path: String,
    remove_source: bool,
) -> Result<SystemMigrationDto, AppError> {
    let summary = SystemMigrationService::new(&state.pool, &state.storage)
        .migrate(&target_path, remove_source)
        .await?;

    Ok(SystemMigrationDto::from(summary))
}
