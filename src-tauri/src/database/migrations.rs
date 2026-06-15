use rusqlite::{Connection, Result};

const MIGRATIONS: &[&str] = &[
    // Migration 1: Create initial tables
    "CREATE TABLE IF NOT EXISTS _migrations (
        version INTEGER PRIMARY KEY,
        applied_at TEXT NOT NULL DEFAULT (datetime('now'))
    );",
    // Migration 2: Projects table
    "CREATE TABLE IF NOT EXISTS projects (
        id TEXT PRIMARY KEY,
        nombre TEXT NOT NULL,
        descripcion TEXT,
        cliente TEXT,
        fecha_creacion TEXT NOT NULL,
        fecha_actualizacion TEXT NOT NULL,
        latitud REAL,
        longitud REAL,
        direccion TEXT,
        colindante_norte TEXT,
        colindante_sur TEXT,
        colindante_este TEXT,
        colindante_oeste TEXT,
        ruta_archivo TEXT,
        miniatura TEXT,
        etiquetas TEXT,
        estado TEXT DEFAULT 'activo'
    );",
    // Migration 3: Full-text search virtual table
    "CREATE VIRTUAL TABLE IF NOT EXISTS projects_fts USING fts5(
        project_id UNINDEXED,
        nombre,
        descripcion,
        cliente,
        direccion,
        etiquetas,
        content='projects',
        content_rowid='rowid'
    );",
    // Migration 4: Triggers to keep FTS in sync
    "CREATE TRIGGER IF NOT EXISTS projects_ai AFTER INSERT ON projects BEGIN
        INSERT INTO projects_fts(rowid, project_id, nombre, descripcion, cliente, direccion, etiquetas)
        VALUES (new.rowid, new.id, new.nombre, new.descripcion, new.cliente, new.direccion, new.etiquetas);
    END;",
    "CREATE TRIGGER IF NOT EXISTS projects_ad AFTER DELETE ON projects BEGIN
        INSERT INTO projects_fts(projects_fts, rowid, project_id, nombre, descripcion, cliente, direccion, etiquetas)
        VALUES ('delete', old.rowid, old.id, old.nombre, old.descripcion, old.cliente, old.direccion, old.etiquetas);
    END;",
    "CREATE TRIGGER IF NOT EXISTS projects_au AFTER UPDATE ON projects BEGIN
        INSERT INTO projects_fts(projects_fts, rowid, project_id, nombre, descripcion, cliente, direccion, etiquetas)
        VALUES ('delete', old.rowid, old.id, old.nombre, old.descripcion, old.cliente, old.direccion, old.etiquetas);
        INSERT INTO projects_fts(rowid, project_id, nombre, descripcion, cliente, direccion, etiquetas)
        VALUES (new.rowid, new.id, new.nombre, new.descripcion, new.cliente, new.direccion, new.etiquetas);
    END;",
    // Migration 5: Indexes for performance
    "CREATE INDEX IF NOT EXISTS idx_projects_lat_lon ON projects(latitud, longitud);",
    "CREATE INDEX IF NOT EXISTS idx_projects_estado ON projects(estado);",
    "CREATE INDEX IF NOT EXISTS idx_projects_fecha ON projects(fecha_actualizacion);",
    // Migration 6: Map sources table (for offline map registry)
    "CREATE TABLE IF NOT EXISTS map_sources (
        id TEXT PRIMARY KEY,
        nombre TEXT NOT NULL,
        tipo TEXT NOT NULL,
        ruta TEXT NOT NULL,
        activo INTEGER DEFAULT 1,
        created_at TEXT NOT NULL
    );",
    // Migration 7: Bookmarks for future map locations
    "CREATE TABLE IF NOT EXISTS bookmarks (
        id TEXT PRIMARY KEY,
        nombre TEXT NOT NULL,
        latitud REAL NOT NULL,
        longitud REAL NOT NULL,
        zoom REAL DEFAULT 14,
        created_at TEXT NOT NULL
    );",
];

pub fn run_migrations(conn: &Connection) -> Result<()> {
    let current_version: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM _migrations",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    for (i, migration) in MIGRATIONS.iter().enumerate() {
        let version = (i + 1) as i32;
        if version > current_version {
            conn.execute_batch(migration)?;
            conn.execute(
                "INSERT INTO _migrations (version) VALUES (?1)",
                rusqlite::params![version],
            )?;
            log::info!("Applied migration {}", version);
        }
    }

    Ok(())
}
