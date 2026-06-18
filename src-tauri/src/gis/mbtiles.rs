use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MbtilesMetadata {
    pub name: Option<String>,
    pub format: Option<String>,
    pub bounds: Option<String>,
    pub center: Option<String>,
    pub minzoom: Option<u8>,
    pub maxzoom: Option<u8>,
    pub description: Option<String>,
    pub attribution: Option<String>,
    pub scheme: Option<String>,
    #[serde(rename = "json")]
    pub json: Option<String>,
}

impl MbtilesMetadata {
    fn from_conn(conn: &Connection) -> Self {
        let mut meta = MbtilesMetadata {
            name: None,
            format: None,
            bounds: None,
            center: None,
            minzoom: None,
            maxzoom: None,
            description: None,
            attribution: None,
            scheme: None,
            json: None,
        };

        if let Ok(mut stmt) = conn.prepare("SELECT name, value FROM metadata") {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            }) {
                for row in rows.flatten() {
                    match row.0.as_str() {
                        "name" => meta.name = Some(row.1),
                        "format" => meta.format = Some(row.1),
                        "bounds" => meta.bounds = Some(row.1),
                        "center" => meta.center = Some(row.1),
                        "minzoom" => meta.minzoom = row.1.parse().ok(),
                        "maxzoom" => meta.maxzoom = row.1.parse().ok(),
                        "description" => meta.description = Some(row.1),
                        "attribution" => meta.attribution = Some(row.1),
                        "scheme" => meta.scheme = Some(row.1),
                        "json" => meta.json = Some(row.1),
                        _ => {}
                    }
                }
            }
        }

        meta
    }
}

pub struct MbtilesReader {
    conn: Connection,
    pub metadata: MbtilesMetadata,
}

impl MbtilesReader {
    pub fn open(path: &Path) -> Result<Self, String> {
        let conn = Connection::open(path)
            .map_err(|e| format!("Error al abrir MBTiles: {e}"))?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA busy_timeout = 5000;
             PRAGMA query_only = ON;",
        )
        .map_err(|e| format!("Error al configurar MBTiles: {e}"))?;

        let metadata = MbtilesMetadata::from_conn(&conn);

        Ok(MbtilesReader { conn, metadata })
    }

    fn needs_tms_flip(&self) -> bool {
        self.metadata.scheme.as_deref() != Some("xyz")
    }

    pub fn get_tile(&self, z: u8, x: u32, y: u32) -> Result<Vec<u8>, String> {
        let tile_row = if self.needs_tms_flip() {
            let max_y = (1u64 << z) - 1;
            max_y.saturating_sub(y as u64) as u32
        } else {
            y
        };

        let tile_data: Vec<u8> = self
            .conn
            .query_row(
                "SELECT tile_data FROM tiles WHERE zoom_level = ?1 AND tile_column = ?2 AND tile_row = ?3",
                params![z as i64, x as i64, tile_row as i64],
                |row| row.get(0),
            )
            .map_err(|e| format!("Tile no encontrado ({z}/{x}/{y}): {e}"))?;

        Ok(tile_data)
    }

    // pub fn has_tile(&self, z: u8, x: u32, y: u32) -> bool {
    //     let tile_row = if self.needs_tms_flip() {
    //         let max_y = (1u64 << z) - 1;
    //         max_y.saturating_sub(y as u64) as u32
    //     } else {
    //         y
    //     };

    //     self.conn
    //         .query_row(
    //             "SELECT 1 FROM tiles WHERE zoom_level = ?1 AND tile_column = ?2 AND tile_row = ?3 LIMIT 1",
    //             params![z as i64, x as i64, tile_row as i64],
    //             |_| Ok(()),
    //         )
    //         .is_ok()
    // }

    pub fn tile_count(&self) -> Result<i64, String> {
        self.conn
            .query_row("SELECT COUNT(*) FROM tiles", [], |row| row.get(0))
            .map_err(|e| format!("Error al contar tiles: {e}"))
    }
}
