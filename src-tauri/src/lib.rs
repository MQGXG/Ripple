mod app;
mod application;
mod commands;
mod domain;
mod dto;
mod error;
mod events;
mod infrastructure;

use tauri::Manager;
use tracing_subscriber::EnvFilter;

use app::state::AppState;
use infrastructure::database::pool;
use infrastructure::filesystem::layout::StorageLayout;
use infrastructure::filesystem::location;
use infrastructure::protocol;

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
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .register_uri_scheme_protocol(protocol::ASSET_PROTOCOL, |ctx, request| {
            protocol::handle_asset_request(ctx, request)
        })
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let system_root = location::read_system_root(&app_data_dir);
            let library_root = location::read_library_root(&app_data_dir);
            let storage =
                StorageLayout::create_with_roots(&app_data_dir, system_root, library_root)?;

            match application::backup::apply_pending_restore(&storage) {
                Ok(Some(applied)) => tracing::warn!(
                    backup = %applied.backup_path,
                    safety = %applied.safety_dir,
                    "pending restore applied"
                ),
                Ok(None) => {}
                Err(error) => tracing::error!(%error, "pending restore failed"),
            }

            let database_path = storage.database_dir.join("app.sqlite");
            let cleanup_root = app_data_dir.clone();
            let cleanup_library = storage.library_dir.clone();
            let cleanup_system_root = app_data_dir.clone();
            let cleanup_system = storage.system_root.clone();

            let pool = tauri::async_runtime::block_on(pool::init_pool(&database_path))?;
            tracing::info!(
                database = %database_path.display(),
                library = %storage.library_dir.display(),
                "storage initialized"
            );

            let state = AppState::new(pool, database_path, storage);
            state
                .import_sessions
                .cleanup_stale(std::time::Duration::from_secs(24 * 3600));
            app.manage(state);

            std::thread::spawn(move || {
                if let Err(error) = location::run_library_cleanup(&cleanup_root, &cleanup_library) {
                    tracing::warn!(%error, "library cleanup failed");
                }
            });

            std::thread::spawn(move || {
                if let Err(error) =
                    location::run_system_cleanup(&cleanup_system_root, &cleanup_system)
                {
                    tracing::warn!(%error, "system data cleanup failed");
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::system_get_app_info,
            commands::system::system_get_storage_info,
            commands::system::system_open_storage_location,
            commands::system::storage_migrate_library,
            commands::system::storage_migrate_system,
            commands::backup::backup_create,
            commands::backup::backup_create_auto,
            commands::backup::backup_inspect,
            commands::backup::backup_prepare_restore,
            commands::backup::app_restart,
            commands::search::search_all,
            commands::settings::settings_get_all,
            commands::settings::settings_set,
            commands::appearance::appearance_background_set_image,
            commands::appearance::appearance_background_clear_image,
            commands::books::books_list,
            commands::books::books_import,
            commands::books::books_get,
            commands::books::books_get_chapters,
            commands::books::books_get_files,
            commands::books::books_export_file,
            commands::books::books_update,
            commands::books::books_delete,
            commands::books::books_list_deleted,
            commands::books::books_restore,
            commands::books::books_purge,
            commands::books::books_purge_all,
            commands::books::books_set_cover,
            commands::books::books_clear_cover,
            commands::book_groups::book_groups_list,
            commands::book_groups::book_groups_create,
            commands::book_groups::book_groups_rename,
            commands::book_groups::book_groups_delete,
            commands::book_groups::books_assign_group,
            commands::document_folders::document_folders_list,
            commands::document_folders::document_folders_create,
            commands::document_folders::document_folders_rename,
            commands::document_folders::document_folders_delete,
            commands::documents::documents_list,
            commands::documents::documents_recent,
            commands::documents::documents_tree,
            commands::documents::documents_outline_list,
            commands::documents::documents_word_total,
            commands::documents::documents_create,
            commands::documents::documents_get,
            commands::documents::documents_update,
            commands::documents::documents_snapshot,
            commands::documents::documents_rename,
            commands::documents::documents_move,
            commands::documents::documents_reorder,
            commands::documents::documents_delete,
            commands::documents::documents_restore,
            commands::documents::documents_purge,
            commands::documents::documents_create_version,
            commands::documents::documents_list_versions,
            commands::documents::documents_get_version,
            commands::documents::documents_history_stats,
            commands::documents::documents_history_cleanup,
            commands::documents::documents_restore_version,
            commands::documents::documents_read_markdown,
            commands::documents::documents_read_text,
            commands::documents::documents_export_markdown,
            commands::documents::documents_export_text,
            commands::documents::documents_export_docx,
            commands::documents::documents_export_epub,
            commands::documents::documents_export_markdown_folder,
            commands::documents::documents_upload_asset,
            commands::writer_works::writer_works_list,
            commands::writer_works::writer_works_create,
            commands::writer_works::writer_works_update,
            commands::writer_works::writer_works_delete,
            commands::writer_works::writer_works_restore,
            commands::writer_works::writer_works_set_cover,
            commands::writer_works::writer_works_clear_cover,
            commands::writer_works::writer_works_set_hidden,
            commands::writer_works::writer_works_move_to_group,
            commands::writer_works::writer_works_purge,
            commands::writer_works::writer_desk_reorder,
            commands::writer_works::writer_import_begin,
            commands::writer_works::writer_import_read_batch,
            commands::writer_works::writer_import_cancel,
            commands::writer_works::writer_import_stage_batch,
            commands::writer_works::writer_import_finish,
            commands::writer_fonts::writer_fonts_list,
            commands::writer_fonts::writer_fonts_import,
            commands::writer_fonts::writer_fonts_delete,
            commands::writer_sounds::writer_sounds_list,
            commands::writer_sounds::writer_sounds_import,
            commands::writer_sounds::writer_sounds_delete,
            commands::writer_work_groups::writer_work_groups_list,
            commands::writer_work_groups::writer_work_groups_create,
            commands::writer_work_groups::writer_work_groups_rename,
            commands::writer_work_groups::writer_work_groups_set_hidden,
            commands::writer_work_groups::writer_work_groups_delete,
            commands::bookmarks::bookmarks_create,
            commands::bookmarks::bookmarks_list,
            commands::bookmarks::bookmarks_delete,
            commands::annotations::highlights_list,
            commands::annotations::highlights_create,
            commands::annotations::highlights_update,
            commands::annotations::highlights_delete,
            commands::annotations::annotations_create,
            commands::annotations::annotations_update,
            commands::annotations::annotations_delete,
            commands::excerpts::excerpts_list,
            commands::excerpts::excerpts_create,
            commands::excerpts::excerpts_update_note,
            commands::excerpts::excerpts_set_tags,
            commands::excerpts::excerpts_delete,
            commands::excerpts::excerpts_delete_many,
            commands::excerpts::excerpts_add_tags_many,
            commands::excerpts::excerpts_export,
            commands::memos::memos_list,
            commands::memos::memos_get,
            commands::memos::memos_create,
            commands::memos::memos_update,
            commands::memos::memos_rename,
            commands::memos::memos_delete,
            commands::memos::memos_restore,
            commands::memos::memos_purge,
            commands::memos::memos_parse_file,
            commands::memos::memos_export_docx,
            commands::memos::memos_export_epub,
            commands::characters::character_groups_list,
            commands::characters::character_groups_create,
            commands::characters::character_groups_rename,
            commands::characters::character_groups_delete,
            commands::characters::character_groups_reorder,
            commands::characters::characters_list,
            commands::characters::characters_get,
            commands::characters::characters_create,
            commands::characters::characters_update,
            commands::characters::characters_delete,
            commands::characters::characters_restore,
            commands::characters::characters_purge,
            commands::characters::characters_reorder,
            commands::characters::characters_scan_appearances,
            commands::characters::characters_appearances_overview,
            commands::characters::characters_appearances,
            commands::character_relations::character_relations_list,
            commands::character_relations::character_relations_create,
            commands::character_relations::character_relations_update,
            commands::character_relations::character_relations_delete,
            commands::foreshadows::foreshadows_list,
            commands::foreshadows::foreshadows_list_deleted,
            commands::foreshadows::foreshadows_create,
            commands::foreshadows::foreshadows_update,
            commands::foreshadows::foreshadows_delete,
            commands::foreshadows::foreshadows_restore,
            commands::foreshadows::foreshadows_purge,
            commands::notes::notes_list,
            commands::notes::notes_create,
            commands::notes::notes_update,
            commands::notes::notes_delete,
            commands::tags::tags_list,
            commands::term_highlights::term_highlights_list,
            commands::term_highlights::term_highlights_create,
            commands::term_highlights::term_highlights_update,
            commands::term_highlights::term_highlights_delete,
            commands::term_highlights::content_color_settings_get,
            commands::term_highlights::content_color_settings_set,
            commands::term_highlights::term_highlights_export,
            commands::term_highlights::term_highlights_import,
            commands::reader::reader_get_progress,
            commands::reader::reader_save_progress,
            commands::reader::reader_get_recent,
            commands::reader_background::reader_background_get,
            commands::reader_background::reader_background_save,
            commands::reader_background::reader_background_set_image,
            commands::reader_background::reader_background_clear_image,
            commands::reader_background::reader_background_reset,
            commands::writer_background::writer_background_get,
            commands::writer_background::writer_background_save,
            commands::writer_background::writer_background_set_image,
            commands::writer_background::writer_background_clear_image,
            commands::writer_background::writer_background_reset,
            commands::reader_window::reader_window_open,
            commands::reader_notes::reader_notes_list,
            commands::reader_notes::reader_notes_create,
            commands::reader_notes::reader_notes_update,
            commands::reader_notes::reader_notes_delete,
            commands::stats::reading_session_record,
            commands::stats::reading_stats_get,
            commands::stats::reading_goals_set,
            commands::stats::writing_session_record,
            commands::stats::writing_stats_get,
            commands::tasks::tasks_list,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
