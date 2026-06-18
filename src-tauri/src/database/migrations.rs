// src/database/migrations.rs
const MIGRATIONS: &[&str] = &[
    // v1: tabla principal proyectos
    "CREATE TABLE IF NOT EXISTS proyectos (
        id               TEXT PRIMARY KEY,
        nombre_proyecto  TEXT
    );",
    // v2: dibujos del mapa (polígonos) por proyecto
    "CREATE TABLE IF NOT EXISTS dibujos_mapa (
        id           TEXT PRIMARY KEY,
        proyecto_id  TEXT NOT NULL REFERENCES proyectos(id) ON DELETE CASCADE
    );",
    "CREATE INDEX IF NOT EXISTS idx_dibujos_proyecto ON dibujos_mapa(proyecto_id);",
    // v3: puntos de cada dibujo
    "CREATE TABLE IF NOT EXISTS puntos (
        dibujo_id  TEXT NOT NULL REFERENCES dibujos_mapa(id) ON DELETE CASCADE,
        num_punto  INTEGER,
        latitud    REAL,
        longitud   REAL,
        PRIMARY KEY (dibujo_id, num_punto)
    );",
    // v4: colindantes de cada dibujo
    "CREATE TABLE IF NOT EXISTS colindantes_dibujo (
        id         TEXT PRIMARY KEY,
        dibujo_id  TEXT NOT NULL REFERENCES dibujos_mapa(id) ON DELETE CASCADE,
        nombre     TEXT
    );",
    "CREATE INDEX IF NOT EXISTS idx_colindantes_dibujo ON colindantes_dibujo(dibujo_id);",
    // v5: archivos Vectorworks por proyecto
    "CREATE TABLE IF NOT EXISTS archivos_vector (
        id                          TEXT PRIMARY KEY,
        proyecto_id                 TEXT NOT NULL REFERENCES proyectos(id) ON DELETE CASCADE,
        ruta_archivo                TEXT,
        fecha_creacion              TEXT NOT NULL,
        fecha_ultima_actualizacion  TEXT NOT NULL
    );",
    "CREATE INDEX IF NOT EXISTS idx_archivos_proyecto ON archivos_vector(proyecto_id);",
    // v6: FTS5 para búsqueda de texto completo sobre nombre_proyecto
    "CREATE VIRTUAL TABLE IF NOT EXISTS proyectos_fts USING fts5(
        project_id UNINDEXED, nombre_proyecto,
        content='proyectos', content_rowid='rowid'  -- ← CORREGIDO: comillas simples
    );",
    // v7: triggers para mantener FTS sincronizado
    "CREATE TRIGGER IF NOT EXISTS after_proyecto_insert AFTER INSERT ON proyectos BEGIN
        INSERT INTO proyectos_fts(rowid, project_id, nombre_proyecto)
        VALUES (new.rowid, new.id, new.nombre_proyecto);
    END;",
    "CREATE TRIGGER IF NOT EXISTS after_proyecto_delete AFTER DELETE ON proyectos BEGIN
        INSERT INTO proyectos_fts(proyectos_fts, rowid, project_id, nombre_proyecto)
        VALUES ('delete', old.rowid, old.id, old.nombre_proyecto);
    END;",
    "CREATE TRIGGER IF NOT EXISTS after_proyecto_update AFTER UPDATE ON proyectos BEGIN
        INSERT INTO proyectos_fts(proyectos_fts, rowid, project_id, nombre_proyecto)
        VALUES ('delete', old.rowid, old.id, old.nombre_proyecto);
        INSERT INTO proyectos_fts(rowid, project_id, nombre_proyecto)
        VALUES (new.rowid, new.id, new.nombre_proyecto);
    END;",
];

pub fn generate_init_sql(path: &str) -> Result<(), std::io::Error> {
    use std::fs::File;
    use std::io::Write;

    let mut file = File::create(path)?;

    writeln!(file, "-- VladMap schema init script")?;
    writeln!(file, "-- Generado automáticamente\n")?;

    for sql in MIGRATIONS {
        writeln!(file, "{}\n", sql)?;
    }

    writeln!(
        file,
        "CREATE TABLE IF NOT EXISTS _migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);\n"
    )?;

    for (i, _) in MIGRATIONS.iter().enumerate() {
        let version = (i + 1) as i64;
        writeln!(file, "INSERT OR IGNORE INTO _migrations (version) VALUES ({});", version)?;
    }

    Ok(())
}

pub fn run_migrations(conn: &rusqlite::Connection) -> Result<(), rusqlite::Error> {
    // ── reset schema si la BD existente tiene un esquema anterior ──
    let has_migrations_table: bool = conn
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='_migrations'")
        .and_then(|mut s| s.exists([]))
        .unwrap_or(false);

    if has_migrations_table {
        let existing_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM _migrations", [], |row| row.get(0))
            .unwrap_or(0);

        if existing_count > 0 && existing_count != MIGRATIONS.len() as i64 {
            conn.execute_batch(
                "DROP TABLE IF EXISTS projects;
                 DROP TABLE IF EXISTS projects_fts;
                 DROP TABLE IF EXISTS proyectos;
                 DROP TABLE IF EXISTS dibujos_mapa;
                 DROP TABLE IF EXISTS puntos;
                 DROP TABLE IF EXISTS colindantes_dibujo;
                 DROP TABLE IF EXISTS archivos_vector;
                 DROP TABLE IF EXISTS proyectos_fts;
                 DROP TABLE IF EXISTS _migrations;",
            )?;
        }
    }

    // ── asegurar tabla de control ──
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;

    let current_version: i64 = conn
        .query_row("SELECT COALESCE(MAX(version), 0) FROM _migrations", [], |row| {
            row.get(0)
        })?;

    // ── aplicar migraciones pendientes ──
    for (i, sql) in MIGRATIONS.iter().enumerate() {
        let version = (i + 1) as i64;
        if version > current_version {
            conn.execute_batch(sql)?;
            conn.execute("INSERT OR IGNORE INTO _migrations (version) VALUES (?1)", [version])?;
        }
    }

    Ok(())
}