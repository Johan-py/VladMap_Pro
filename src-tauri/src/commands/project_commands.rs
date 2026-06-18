use tauri::State;

use crate::database::Database;
use crate::models::*;
use crate::repositories;

#[tauri::command]
pub fn create_project(
    db: State<'_, Database>,
    input: CreateProyecto,
) -> Result<ProyectoVlasMap, String> {
    repositories::create_proyecto(&db, input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_project(
    db: State<'_, Database>,
    id: String,
) -> Result<ProyectoVlasMap, String> {
    repositories::get_proyecto(&db, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_projects(
    db: State<'_, Database>,
    query: String,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<ProyectoVlasMap>, String> {
    repositories::search_proyectos(&db, &query, limit.unwrap_or(50), offset.unwrap_or(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_project(
    db: State<'_, Database>,
    input: UpdateProyecto,
) -> Result<ProyectoVlasMap, String> {
    repositories::update_proyecto(&db, input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_project(db: State<'_, Database>, id: String) -> Result<bool, String> {
    repositories::delete_proyecto(&db, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_projects(
    db: State<'_, Database>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<ProyectoResumen>, String> {
    repositories::list_proyectos(&db, limit.unwrap_or(50), offset.unwrap_or(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_map_markers(
    db: State<'_, Database>,
) -> Result<Vec<ProyectoMarker>, String> {
    repositories::get_map_markers(&db).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_project_count(db: State<'_, Database>) -> Result<i64, String> {
    repositories::get_proyecto_count(&db).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_db_stats(db: State<'_, Database>) -> Result<repositories::DbStats, String> {
    repositories::get_db_stats(&db).map_err(|e| e.to_string())
}
