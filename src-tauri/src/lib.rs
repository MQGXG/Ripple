mod app;
mod commands;
mod error;
mod infrastructure;

use tauri::Manager;
use tracing_subscriber::EnvFilter;

use app::state::AppState;
use infrastructure::database::pool;

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("ripple=info,tauri=warn"));

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_tracing();

    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let database_dir = app_data_dir.join("database");
            std::fs::create_dir_all(&database_dir)?;
            let database_path = database_dir.join("app.sqlite");

            let pool = tauri::async_runtime::block_on(pool::init_pool(&database_path))?;
            tracing::info!(path = %database_path.display(), "database initialized");

            app.manage(AppState::new(pool, database_path));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::system_get_app_info,
            commands::system::system_get_storage_info,
            commands::books::books_list,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
