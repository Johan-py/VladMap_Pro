use tauri::State;
use crate::database::Database;

#[tauri::command]
pub fn open_file_with_app(ruta: String) -> Result<(), String> {
    tauri_plugin_opener::open_path(&ruta, None::<&str>)
        .map_err(|e| format!("No se pudo abrir el archivo: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn get_project_count(db: State<'_, Database>) -> Result<i64, String> {
    let conn = db.conn();
    conn.query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
        .map_err(|e| format!("Error al contar proyectos: {e}"))
}

#[tauri::command]
pub fn get_db_stats(db: State<'_, Database>) -> Result<String, String> {
    let conn = db.conn();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    let size: f64 = conn
        .query_row("SELECT page_count * page_size / 1024.0 FROM pragma_page_count, pragma_page_size", [], |row| row.get(0))
        .unwrap_or(0.0);
    Ok(serde_json::json!({
        "project_count": count,
        "db_size_kb": size
    })
    .to_string())
}
