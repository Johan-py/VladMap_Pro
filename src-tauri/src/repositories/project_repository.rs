use rusqlite::{params, Connection};

use crate::database::Database;
use crate::models::*;

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Project not found: {0}")]
    NotFound(String),
}

impl From<RepositoryError> for String {
    fn from(e: RepositoryError) -> String {
        e.to_string()
    }
}

// ── helpers ──────────────────────────────────────────────────────────

fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

fn gen_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn insert_puntos(conn: &Connection, dibujo_id: &str, puntos: &[Punto]) -> Result<(), rusqlite::Error> {
    let mut stmt = conn.prepare(
        "INSERT INTO puntos (dibujo_id, num_punto, latitud, longitud) VALUES (?1, ?2, ?3, ?4)",
    )?;
    for p in puntos {
        stmt.execute(params![dibujo_id, p.num_punto, p.latitud, p.longitud])?;
    }
    Ok(())
}

fn insert_colindante(conn: &Connection, dibujo_id: &str, c: &CreateColindante) -> Result<(), rusqlite::Error> {
    let cid = c.id.clone().filter(|x| !x.is_empty()).unwrap_or_else(gen_id);
    conn.execute(
        "INSERT INTO colindantes_dibujo (id, dibujo_id, nombre) VALUES (?1, ?2, ?3)",
        params![cid, dibujo_id, c.nombre],
    )?;
    Ok(())
}

fn insert_dibujo(conn: &Connection, proyecto_id: &str, d: &CreateDibujoMapa) -> Result<(), rusqlite::Error> {
    let did = d.id.clone().filter(|x| !x.is_empty()).unwrap_or_else(gen_id);
    conn.execute(
        "INSERT INTO dibujos_mapa (id, proyecto_id) VALUES (?1, ?2)",
        params![did, proyecto_id],
    )?;
    insert_puntos(conn, &did, &d.puntos)?;
    for c in &d.colindantes {
        insert_colindante(conn, &did, c)?;
    }
    Ok(())
}

fn insert_archivo(conn: &Connection, proyecto_id: &str, a: &CreateArchivoVector) -> Result<(), rusqlite::Error> {
    let aid = a.id.clone().filter(|x| !x.is_empty()).unwrap_or_else(gen_id);
    conn.execute(
        "INSERT INTO archivos_vector (id, proyecto_id, ruta_archivo, fecha_creacion, fecha_ultima_actualizacion)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![aid, proyecto_id, a.ruta_archivo, now(), now()],
    )?;
    Ok(())
}

fn delete_children(conn: &Connection, proyecto_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM puntos WHERE dibujo_id IN (SELECT id FROM dibujos_mapa WHERE proyecto_id = ?1)", [proyecto_id])?;
    conn.execute("DELETE FROM colindantes_dibujo WHERE dibujo_id IN (SELECT id FROM dibujos_mapa WHERE proyecto_id = ?1)", [proyecto_id])?;
    conn.execute("DELETE FROM dibujos_mapa WHERE proyecto_id = ?1", [proyecto_id])?;
    conn.execute("DELETE FROM archivos_vector WHERE proyecto_id = ?1", [proyecto_id])?;
    Ok(())
}

// ── read helpers ─────────────────────────────────────────────────────

fn load_puntos(conn: &Connection, dibujo_id: &str) -> Result<Vec<Punto>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT num_punto, latitud, longitud FROM puntos WHERE dibujo_id = ?1 ORDER BY num_punto",
    )?;
    let rows = stmt.query_map([dibujo_id], |row| {
        Ok(Punto {
            num_punto: row.get(0)?,
            latitud: row.get(1)?,
            longitud: row.get(2)?,
        })
    })?;
    let mut res = Vec::new();
    for r in rows {
        res.push(r?);
    }
    Ok(res)
}

fn load_colindantes(conn: &Connection, dibujo_id: &str) -> Result<Vec<Colindante>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre FROM colindantes_dibujo WHERE dibujo_id = ?1",
    )?;
    let rows = stmt.query_map([dibujo_id], |row| {
        Ok(Colindante {
            id: row.get(0)?,
            nombre: row.get(1)?,
        })
    })?;
    let mut res = Vec::new();
    for r in rows {
        res.push(r?);
    }
    Ok(res)
}

fn load_dibujos(conn: &Connection, proyecto_id: &str) -> Result<Vec<DibujoMapa>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id FROM dibujos_mapa WHERE proyecto_id = ?1",
    )?;
    let dib_ids: Vec<String> = stmt
        .query_map([proyecto_id], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    let mut dibujos = Vec::new();
    for id in dib_ids {
        let puntos = load_puntos(conn, &id)?;
        let colindantes = load_colindantes(conn, &id)?;
        dibujos.push(DibujoMapa { id, puntos, colindantes });
    }
    Ok(dibujos)
}

fn load_archivos(conn: &Connection, proyecto_id: &str) -> Result<Vec<ArchivoVector>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, ruta_archivo, fecha_creacion, fecha_ultima_actualizacion
         FROM archivos_vector WHERE proyecto_id = ?1",
    )?;
    let rows = stmt.query_map([proyecto_id], |row| {
        Ok(ArchivoVector {
            id: row.get(0)?,
            ruta_archivo: row.get(1)?,
            fecha_creacion: row.get(2)?,
            fecha_ultima_actualizacion: row.get(3)?,
        })
    })?;
    let mut res = Vec::new();
    for r in rows {
        res.push(r?);
    }
    Ok(res)
}

fn get_proyecto_by_id(conn: &Connection, id: &str) -> Result<ProyectoVlasMap, RepositoryError> {
    let nombre: Option<String> = conn
        .query_row(
            "SELECT nombre_proyecto FROM proyectos WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => RepositoryError::NotFound(id.to_string()),
            other => RepositoryError::Database(other),
        })?;

    let dibujo_mapa = load_dibujos(conn, id)?;
    let archivo_vector = load_archivos(conn, id)?;

    Ok(ProyectoVlasMap {
        id: id.to_string(),
        nombre_proyecto: nombre,
        dibujo_mapa,
        archivo_vector,
    })
}

// ── public API ───────────────────────────────────────────────────────

pub fn create_proyecto(db: &Database, input: CreateProyecto) -> Result<ProyectoVlasMap, RepositoryError> {
    let conn = db.conn();
    let id = gen_id();

    conn.execute(
        "INSERT INTO proyectos (id, nombre_proyecto) VALUES (?1, ?2)",
        params![id, input.nombre_proyecto],
    )?;

    for d in &input.dibujo_mapa {
        insert_dibujo(&conn, &id, d)?;
    }

    for a in &input.archivo_vector {
        insert_archivo(&conn, &id, a)?;
    }

    get_proyecto_by_id(&conn, &id)
}

pub fn get_proyecto(db: &Database, id: &str) -> Result<ProyectoVlasMap, RepositoryError> {
    let conn = db.conn();
    get_proyecto_by_id(&conn, id)
}

pub fn search_proyectos(
    db: &Database,
    query: &str,
    limit: i64,
    offset: i64,
) -> Result<Vec<ProyectoVlasMap>, RepositoryError> {
    let conn = db.conn();

    let ids: Vec<String> = if query.is_empty() {
        let mut stmt = conn.prepare(
            "SELECT id FROM proyectos ORDER BY rowid DESC LIMIT ?1 OFFSET ?2",
        )?;
        let rows = stmt.query_map(params![limit, offset], |row| row.get(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    } else {
        let fts_query = query
            .split_whitespace()
            .map(|w| format!("\"{}\"", w.replace('"', "")))
            .collect::<Vec<_>>()
            .join(" OR ");

        let mut stmt = conn.prepare(
            "SELECT project_id FROM proyectos_fts
             WHERE proyectos_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2 OFFSET ?3",
        )?;
        let rows = stmt.query_map(params![fts_query, limit, offset], |row| {
            row.get::<_, String>(0)
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let mut results = Vec::new();
    for id in ids {
        if let Ok(p) = get_proyecto_by_id(&conn, &id) {
            results.push(p);
        }
    }
    Ok(results)
}

pub fn update_proyecto(db: &Database, input: UpdateProyecto) -> Result<ProyectoVlasMap, RepositoryError> {
    let conn = db.conn();

    if let Some(ref nombre) = input.nombre_proyecto {
        conn.execute(
            "UPDATE proyectos SET nombre_proyecto = ?1 WHERE id = ?2",
            params![nombre, input.id],
        )?;
    }

    if let Some(ref dibujos) = input.dibujo_mapa {
        conn.execute(
            "DELETE FROM puntos WHERE dibujo_id IN (SELECT id FROM dibujos_mapa WHERE proyecto_id = ?1)",
            [&input.id],
        )?;
        conn.execute(
            "DELETE FROM colindantes_dibujo WHERE dibujo_id IN (SELECT id FROM dibujos_mapa WHERE proyecto_id = ?1)",
            [&input.id],
        )?;
        conn.execute("DELETE FROM dibujos_mapa WHERE proyecto_id = ?1", [&input.id])?;

        for d in dibujos {
            insert_dibujo(&conn, &input.id, d)?;
        }
    }

    if let Some(ref archivos) = input.archivo_vector {
        conn.execute("DELETE FROM archivos_vector WHERE proyecto_id = ?1", [&input.id])?;
        for a in archivos {
            insert_archivo(&conn, &input.id, a)?;
        }
    }

    get_proyecto_by_id(&conn, &input.id)
}

pub fn delete_proyecto(db: &Database, id: &str) -> Result<bool, RepositoryError> {
    let conn = db.conn();
    delete_children(&conn, id)?;
    let rows = conn.execute("DELETE FROM proyectos WHERE id = ?1", [id])?;
    Ok(rows > 0)
}

pub fn list_proyectos(
    db: &Database,
    limit: i64,
    offset: i64,
) -> Result<Vec<ProyectoResumen>, RepositoryError> {
    let conn = db.conn();

    let mut stmt = conn.prepare(
        "SELECT p.id, p.nombre_proyecto,
                (SELECT COUNT(*) FROM dibujos_mapa WHERE proyecto_id = p.id) AS num_dibujos,
                (SELECT COUNT(*) FROM archivos_vector WHERE proyecto_id = p.id) AS num_archivos
         FROM proyectos p
         ORDER BY p.rowid DESC
         LIMIT ?1 OFFSET ?2",
    )?;

    let rows = stmt.query_map(params![limit, offset], |row| {
        Ok(ProyectoResumen {
            id: row.get(0)?,
            nombre_proyecto: row.get(1)?,
            num_dibujos: row.get(2)?,
            num_archivos: row.get(3)?,
            primer_punto: None,
        })
    })?;

    let mut res: Vec<ProyectoResumen> = Vec::new();
    for r in rows {
        let mut p = r?;
        // attach first point of first drawing
        if let Ok(pt) = conn.query_row(
            "SELECT pt.num_punto, pt.latitud, pt.longitud FROM puntos pt
             JOIN dibujos_mapa d ON d.id = pt.dibujo_id
             WHERE d.proyecto_id = ?1
             ORDER BY pt.num_punto LIMIT 1",
            [&p.id],
            |row| {
                Ok(Punto {
                    num_punto: row.get(0)?,
                    latitud: row.get(1)?,
                    longitud: row.get(2)?,
                })
            },
        ) {
            p.primer_punto = Some(pt);
        }
        res.push(p);
    }
    Ok(res)
}

pub fn get_map_markers(db: &Database) -> Result<Vec<ProyectoMarker>, RepositoryError> {
    let conn = db.conn();

    let mut stmt = conn.prepare(
        "SELECT p.id, p.nombre_proyecto, pt.latitud, pt.longitud
         FROM proyectos p
         JOIN dibujos_mapa d ON d.proyecto_id = p.id
         JOIN puntos pt ON pt.dibujo_id = d.id
         WHERE pt.latitud IS NOT NULL AND pt.longitud IS NOT NULL
         GROUP BY p.id
         HAVING pt.num_punto = MIN(pt.num_punto)
         ORDER BY p.rowid DESC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(ProyectoMarker {
            id: row.get(0)?,
            nombre_proyecto: row.get(1)?,
            latitud: row.get(2)?,
            longitud: row.get(3)?,
        })
    })?;

    let mut markers = Vec::new();
    for r in rows {
        markers.push(r?);
    }
    Ok(markers)
}

pub fn get_proyecto_count(db: &Database) -> Result<i64, RepositoryError> {
    let conn = db.conn();
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM proyectos", [], |row| row.get(0))?;
    Ok(count)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DbStats {
    pub total_proyectos: i64,
    pub total_dibujos: i64,
    pub total_puntos: i64,
    pub total_colindantes: i64,
    pub total_archivos: i64,
}

pub fn get_db_stats(db: &Database) -> Result<DbStats, RepositoryError> {
    let conn = db.conn();

    let total_proyectos: i64 =
        conn.query_row("SELECT COUNT(*) FROM proyectos", [], |row| row.get(0))?;
    let total_dibujos: i64 =
        conn.query_row("SELECT COUNT(*) FROM dibujos_mapa", [], |row| row.get(0))?;
    let total_puntos: i64 =
        conn.query_row("SELECT COUNT(*) FROM puntos", [], |row| row.get(0))?;
    let total_colindantes: i64 =
        conn.query_row("SELECT COUNT(*) FROM colindantes_dibujo", [], |row| row.get(0))?;
    let total_archivos: i64 =
        conn.query_row("SELECT COUNT(*) FROM archivos_vector", [], |row| row.get(0))?;

    Ok(DbStats {
        total_proyectos,
        total_dibujos,
        total_puntos,
        total_colindantes,
        total_archivos,
    })
}
