use rusqlite::{params, Connection, Result};
use crate::models::{Project, CreateProject, UpdateProject, ProjectFilter, ProjectSummary};
use uuid::Uuid;
use chrono::Utc;

pub struct ProjectRepository;

impl ProjectRepository {
    pub fn create(conn: &Connection, input: CreateProject) -> Result<Project> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO projects (id, nombre, descripcion, cliente, fecha_creacion, fecha_actualizacion,
             latitud, longitud, direccion, colindante_norte, colindante_sur, colindante_este,
             colindante_oeste, ruta_archivo, etiquetas, estado)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                id,
                input.nombre,
                input.descripcion,
                input.cliente,
                now,
                now,
                input.latitud,
                input.longitud,
                input.direccion,
                input.colindante_norte,
                input.colindante_sur,
                input.colindante_este,
                input.colindante_oeste,
                input.ruta_archivo,
                input.etiquetas,
                input.estado.unwrap_or_else(|| "activo".to_string()),
            ],
        )?;

        Self::find_by_id(conn, &id)
    }

    pub fn find_by_id(conn: &Connection, id: &str) -> Result<Project> {
        conn.query_row(
            "SELECT id, nombre, descripcion, cliente, fecha_creacion, fecha_actualizacion,
             latitud, longitud, direccion, colindante_norte, colindante_sur, colindante_este,
             colindante_oeste, ruta_archivo, miniatura, etiquetas, estado
             FROM projects WHERE id = ?1",
            params![id],
            |row| {
                Ok(Project {
                    id: row.get(0)?,
                    nombre: row.get(1)?,
                    descripcion: row.get(2)?,
                    cliente: row.get(3)?,
                    fecha_creacion: row.get(4)?,
                    fecha_actualizacion: row.get(5)?,
                    latitud: row.get(6)?,
                    longitud: row.get(7)?,
                    direccion: row.get(8)?,
                    colindante_norte: row.get(9)?,
                    colindante_sur: row.get(10)?,
                    colindante_este: row.get(11)?,
                    colindante_oeste: row.get(12)?,
                    ruta_archivo: row.get(13)?,
                    miniatura: row.get(14)?,
                    etiquetas: row.get(15)?,
                    estado: row.get(16)?,
                })
            },
        )
    }

    pub fn search(conn: &Connection, filter: &ProjectFilter) -> Result<Vec<Project>> {
        let mut sql = String::from(
            "SELECT id, nombre, descripcion, cliente, fecha_creacion, fecha_actualizacion,
             latitud, longitud, direccion, colindante_norte, colindante_sur, colindante_este,
             colindante_oeste, ruta_archivo, miniatura, etiquetas, estado FROM projects WHERE 1=1",
        );
        let mut param_values: Vec<String> = Vec::new();

        if let Some(ref query) = filter.query {
            if !query.is_empty() {
                sql.push_str(
                    " AND id IN (SELECT project_id FROM projects_fts WHERE projects_fts MATCH ?1)"
                );
                let fts_query = query
                    .split_whitespace()
                    .map(|w| format!("{w}*"))
                    .collect::<Vec<_>>()
                    .join(" ");
                param_values.push(format!("\"{fts_query}\""));
            }
        }

        if let Some(ref estado) = filter.estado {
            let idx = param_values.len() + 1;
            sql.push_str(&format!(" AND estado = ?{idx}"));
            param_values.push(estado.clone());
        }

        sql.push_str(" ORDER BY fecha_actualizacion DESC LIMIT 500");

        let mut stmt = conn.prepare(&sql)?;

        let params_refs: Vec<&dyn rusqlite::types::ToSql> =
            param_values.iter().map(|s| s as &dyn rusqlite::types::ToSql).collect();

        let rows = stmt.query_map(params_refs.as_slice(), |row| {
            Ok(Project {
                id: row.get(0)?,
                nombre: row.get(1)?,
                descripcion: row.get(2)?,
                cliente: row.get(3)?,
                fecha_creacion: row.get(4)?,
                fecha_actualizacion: row.get(5)?,
                latitud: row.get(6)?,
                longitud: row.get(7)?,
                direccion: row.get(8)?,
                colindante_norte: row.get(9)?,
                colindante_sur: row.get(10)?,
                colindante_este: row.get(11)?,
                colindante_oeste: row.get(12)?,
                ruta_archivo: row.get(13)?,
                miniatura: row.get(14)?,
                etiquetas: row.get(15)?,
                estado: row.get(16)?,
            })
        })?;

        rows.collect()
    }

    pub fn update(conn: &Connection, input: UpdateProject) -> Result<Project> {
        let now = Utc::now().to_rfc3339();
        let mut sql = String::from("UPDATE projects SET fecha_actualizacion = ?1");
        let mut params_list: Vec<Box<dyn rusqlite::types::ToSql>> =
            vec![Box::new(now.clone())];
        let mut param_idx = 2;

        if let Some(ref v) = input.nombre {
            sql.push_str(&format!(", nombre = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.descripcion {
            sql.push_str(&format!(", descripcion = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.cliente {
            sql.push_str(&format!(", cliente = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.latitud {
            sql.push_str(&format!(", latitud = ?{param_idx}"));
            params_list.push(Box::new(*v));
            param_idx += 1;
        }
        if let Some(ref v) = input.longitud {
            sql.push_str(&format!(", longitud = ?{param_idx}"));
            params_list.push(Box::new(*v));
            param_idx += 1;
        }
        if let Some(ref v) = input.direccion {
            sql.push_str(&format!(", direccion = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.colindante_norte {
            sql.push_str(&format!(", colindante_norte = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.colindante_sur {
            sql.push_str(&format!(", colindante_sur = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.colindante_este {
            sql.push_str(&format!(", colindante_este = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.colindante_oeste {
            sql.push_str(&format!(", colindante_oeste = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.ruta_archivo {
            sql.push_str(&format!(", ruta_archivo = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.etiquetas {
            sql.push_str(&format!(", etiquetas = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }
        if let Some(ref v) = input.estado {
            sql.push_str(&format!(", estado = ?{param_idx}"));
            params_list.push(Box::new(v.clone()));
            param_idx += 1;
        }

        sql.push_str(&format!(" WHERE id = ?{param_idx}"));
        params_list.push(Box::new(input.id.clone()));

        let params_refs: Vec<&dyn rusqlite::types::ToSql> =
            params_list.iter().map(|p| p.as_ref()).collect();

        conn.execute(&sql, params_refs.as_slice())?;

        Self::find_by_id(conn, &input.id)
    }

    pub fn delete(conn: &Connection, id: &str) -> Result<bool> {
        let rows = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
        Ok(rows > 0)
    }

    pub fn list_all(conn: &Connection) -> Result<Vec<ProjectSummary>> {
        let mut stmt = conn.prepare(
            "SELECT id, nombre, cliente, latitud, longitud, direccion, estado, fecha_actualizacion
             FROM projects ORDER BY fecha_actualizacion DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ProjectSummary {
                id: row.get(0)?,
                nombre: row.get(1)?,
                cliente: row.get(2)?,
                latitud: row.get(3)?,
                longitud: row.get(4)?,
                direccion: row.get(5)?,
                estado: row.get(6)?,
                fecha_actualizacion: row.get(7)?,
            })
        })?;
        rows.collect()
    }

    pub fn get_map_markers(conn: &Connection) -> Result<Vec<ProjectSummary>> {
        let mut stmt = conn.prepare(
            "SELECT id, nombre, cliente, latitud, longitud, direccion, estado, fecha_actualizacion
             FROM projects WHERE latitud IS NOT NULL AND longitud IS NOT NULL
             ORDER BY fecha_actualizacion DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ProjectSummary {
                id: row.get(0)?,
                nombre: row.get(1)?,
                cliente: row.get(2)?,
                latitud: row.get(3)?,
                longitud: row.get(4)?,
                direccion: row.get(5)?,
                estado: row.get(6)?,
                fecha_actualizacion: row.get(7)?,
            })
        })?;
        rows.collect()
    }
}
