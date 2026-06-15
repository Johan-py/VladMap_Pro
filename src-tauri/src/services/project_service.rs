use crate::database::Database;
use crate::models::*;
use crate::repositories::ProjectRepository;

pub struct ProjectService;

impl ProjectService {
    pub fn create(db: &Database, input: CreateProject) -> Result<Project, String> {
        let nombre = input.nombre.trim().to_string();
        if nombre.is_empty() {
            return Err("El nombre del proyecto no puede estar vacío".to_string());
        }

        let conn = db.conn();
        ProjectRepository::create(&conn, CreateProject { nombre, ..input })
            .map_err(|e| format!("Error al crear proyecto: {e}"))
    }

    pub fn find_by_id(db: &Database, id: &str) -> Result<Project, String> {
        let conn = db.conn();
        ProjectRepository::find_by_id(&conn, id)
            .map_err(|e| format!("Proyecto no encontrado: {e}"))
    }

    pub fn search(db: &Database, filter: &ProjectFilter) -> Result<Vec<Project>, String> {
        let conn = db.conn();
        ProjectRepository::search(&conn, filter)
            .map_err(|e| format!("Error en búsqueda: {e}"))
    }

    pub fn update(db: &Database, input: UpdateProject) -> Result<Project, String> {
        let conn = db.conn();
        // Verify exists
        ProjectRepository::find_by_id(&conn, &input.id)
            .map_err(|_| "Proyecto no encontrado".to_string())?;

        ProjectRepository::update(&conn, input)
            .map_err(|e| format!("Error al actualizar proyecto: {e}"))
    }

    pub fn delete(db: &Database, id: &str) -> Result<bool, String> {
        let conn = db.conn();
        ProjectRepository::delete(&conn, id)
            .map_err(|e| format!("Error al eliminar proyecto: {e}"))
    }

    pub fn list_all(db: &Database) -> Result<Vec<ProjectSummary>, String> {
        let conn = db.conn();
        ProjectRepository::list_all(&conn)
            .map_err(|e| format!("Error al listar proyectos: {e}"))
    }

    pub fn get_map_markers(db: &Database) -> Result<Vec<ProjectSummary>, String> {
        let conn = db.conn();
        ProjectRepository::get_map_markers(&conn)
            .map_err(|e| format!("Error al obtener marcadores: {e}"))
    }
}
