mod commands;
mod config;
mod gis;

use config::AppConfig;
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
            let config = AppConfig::new(data_dir);
            config.ensure_dirs().expect("Failed to create data directories");

            app.manage(config);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_available_maps,
            commands::get_map_metadata,
            commands::get_tile,
            commands::get_map_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
