mod commands;
mod config;
mod database;
mod gis;
mod models;
mod repositories;

use config::AppConfig;
use database::{migrations, Database};
use std::path::PathBuf;
use tauri::Manager;

fn get_app_data_dir(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let data_dir = get_app_data_dir(app.handle());
            let config = AppConfig::new(data_dir.clone());
            config.ensure_dirs().expect("Failed to create data directories");

            let db_path = data_dir.join("data").join("vladmap.db");

            let init_sql_path = data_dir.join("init.sql");
            if let Err(e) = migrations::generate_init_sql(init_sql_path.to_str().unwrap()) {
                eprintln!("Warning: failed to generate init.sql: {}", e);
            }

            let database =
                Database::new(db_path).expect("Failed to initialize database");

            app.manage(config);
            app.manage(database);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_available_maps,
            commands::get_map_metadata,
            commands::get_tile,
            commands::get_map_config,
            commands::create_project,
            commands::get_project,
            commands::search_projects,
            commands::update_project,
            commands::delete_project,
            commands::list_projects,
            commands::get_map_markers,
            commands::get_project_count,
            commands::get_db_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
