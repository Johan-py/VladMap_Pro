use tauri::State;
use crate::database::Database;
use crate::models::*;
use crate::services::ProjectService;

#[tauri::command]
pub fn create_project(db: State<'_, Database>, input: CreateProject) -> Result<Project, String> {
    ProjectService::create(&db, input)
}

#[tauri::command]
pub fn get_project(db: State<'_, Database>, id: String) -> Result<Project, String> {
    ProjectService::find_by_id(&db, &id)
}

#[tauri::command]
pub fn search_projects(db: State<'_, Database>, filter: ProjectFilter) -> Result<Vec<Project>, String> {
    ProjectService::search(&db, &filter)
}

#[tauri::command]
pub fn update_project(db: State<'_, Database>, input: UpdateProject) -> Result<Project, String> {
    ProjectService::update(&db, input)
}

#[tauri::command]
pub fn delete_project(db: State<'_, Database>, id: String) -> Result<bool, String> {
    ProjectService::delete(&db, &id)
}

#[tauri::command]
pub fn list_projects(db: State<'_, Database>) -> Result<Vec<ProjectSummary>, String> {
    ProjectService::list_all(&db)
}

#[tauri::command]
pub fn get_map_markers(db: State<'_, Database>) -> Result<Vec<ProjectSummary>, String> {
    ProjectService::get_map_markers(&db)
}
