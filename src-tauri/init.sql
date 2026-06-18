-- VladMap schema init script
-- Generado automáticamente

CREATE TABLE IF NOT EXISTS proyectos (
        id               TEXT PRIMARY KEY,
        nombre_proyecto  TEXT
    );

CREATE TABLE IF NOT EXISTS dibujos_mapa (
        id           TEXT PRIMARY KEY,
        proyecto_id  TEXT NOT NULL REFERENCES proyectos(id) ON DELETE CASCADE
    );

CREATE INDEX IF NOT EXISTS idx_dibujos_proyecto ON dibujos_mapa(proyecto_id);

CREATE TABLE IF NOT EXISTS puntos (
        dibujo_id  TEXT NOT NULL REFERENCES dibujos_mapa(id) ON DELETE CASCADE,
        num_punto  INTEGER,
        latitud    REAL,
        longitud   REAL,
        PRIMARY KEY (dibujo_id, num_punto)
    );

CREATE TABLE IF NOT EXISTS colindantes_dibujo (
        id         TEXT PRIMARY KEY,
        dibujo_id  TEXT NOT NULL REFERENCES dibujos_mapa(id) ON DELETE CASCADE,
        nombre     TEXT
    );

CREATE INDEX IF NOT EXISTS idx_colindantes_dibujo ON colindantes_dibujo(dibujo_id);

CREATE TABLE IF NOT EXISTS archivos_vector (
        id                          TEXT PRIMARY KEY,
        proyecto_id                 TEXT NOT NULL REFERENCES proyectos(id) ON DELETE CASCADE,
        ruta_archivo                TEXT,
        fecha_creacion              TEXT NOT NULL,
        fecha_ultima_actualizacion  TEXT NOT NULL
    );

CREATE INDEX IF NOT EXISTS idx_archivos_proyecto ON archivos_vector(proyecto_id);

CREATE VIRTUAL TABLE IF NOT EXISTS proyectos_fts USING fts5(
        project_id UNINDEXED, nombre_proyecto,
        content='proyectos', content_rowid='rowid'  -- ← CORREGIDO: comillas simples
    );

CREATE TRIGGER IF NOT EXISTS after_proyecto_insert AFTER INSERT ON proyectos BEGIN
        INSERT INTO proyectos_fts(rowid, project_id, nombre_proyecto)
        VALUES (new.rowid, new.id, new.nombre_proyecto);
    END;

CREATE TRIGGER IF NOT EXISTS after_proyecto_delete AFTER DELETE ON proyectos BEGIN
        INSERT INTO proyectos_fts(proyectos_fts, rowid, project_id, nombre_proyecto)
        VALUES ('delete', old.rowid, old.id, old.nombre_proyecto);
    END;

CREATE TRIGGER IF NOT EXISTS after_proyecto_update AFTER UPDATE ON proyectos BEGIN
        INSERT INTO proyectos_fts(proyectos_fts, rowid, project_id, nombre_proyecto)
        VALUES ('delete', old.rowid, old.id, old.nombre_proyecto);
        INSERT INTO proyectos_fts(rowid, project_id, nombre_proyecto)
        VALUES (new.rowid, new.id, new.nombre_proyecto);
    END;

CREATE TABLE IF NOT EXISTS _migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT OR IGNORE INTO _migrations (version) VALUES (1);
INSERT OR IGNORE INTO _migrations (version) VALUES (2);
INSERT OR IGNORE INTO _migrations (version) VALUES (3);
INSERT OR IGNORE INTO _migrations (version) VALUES (4);
INSERT OR IGNORE INTO _migrations (version) VALUES (5);
INSERT OR IGNORE INTO _migrations (version) VALUES (6);
INSERT OR IGNORE INTO _migrations (version) VALUES (7);
INSERT OR IGNORE INTO _migrations (version) VALUES (8);
INSERT OR IGNORE INTO _migrations (version) VALUES (9);
INSERT OR IGNORE INTO _migrations (version) VALUES (10);
INSERT OR IGNORE INTO _migrations (version) VALUES (11);
INSERT OR IGNORE INTO _migrations (version) VALUES (12);
