mod commands;
mod config;
mod database;
mod gis;
mod models;
mod repositories;
mod services;

use config::AppConfig;
use database::Database;
use std::path::PathBuf;
use tauri::Manager;

fn get_app_data_dir(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let data_dir = get_app_data_dir(app.handle());
            let config = AppConfig::new(data_dir);
            config.ensure_dirs().expect("Failed to create data directories");

            let db = Database::new(&config.db_path)
                .expect("Failed to open database");
            db.run_migrations().expect("Failed to run migrations");

            app.manage(db);
            app.manage(config);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::create_project,
            commands::get_project,
            commands::search_projects,
            commands::update_project,
            commands::delete_project,
            commands::list_projects,
            commands::get_map_markers,
            commands::open_file_with_app,
            commands::get_project_count,
            commands::get_db_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
