# VladMap_Pro

Aplicación de escritorio para arquitectos — repositorio visual de proyectos arquitectónicos georreferenciados sobre mapa offline de Cochabamba.

## Stack

| Capa | Tecnología |
|------|-----------|
| Frontend | SvelteKit 5 + TypeScript + TailwindCSS 4 |
| Mapas | MapLibre GL JS v4 |
| Backend | Rust + Tauri v2 |
| Persistencia | SQLite + FTS5 (búsqueda de texto completo) |
| GIS | MBTiles (offline), GeoJSON (capas), GDAL (futuro) |

---

## Estructura del proyecto

```
VladMap_Pro/
├── src/                          # Frontend SvelteKit
│   ├── app.html                  # HTML raíz
│   ├── app.css                   # Estilos globales + Tailwind
│   ├── routes/
│   │   ├── +layout.svelte        # Layout principal (sidebar + mapa)
│   │   ├── +layout.ts            # SSR desactivado (SPA)
│   │   ├── +page.svelte          # Página principal (mapa)
│   │   ├── projects/
│   │   │   └── +page.svelte      # Lista de proyectos
│   │   └── settings/
│   │       └── +page.svelte      # Configuración
│   └── lib/
│       ├── api/
│       │   └── projects.ts       # Capa de comunicación con Rust (invoke)
│       ├── stores/
│       │   ├── projects.ts       # Store de proyectos
│       │   ├── map.ts            # Store del estado del mapa
│       │   └── ui.ts             # Store de estado de UI
│       ├── map/
│       │   └── maplibre.ts       # Integración MapLibre GL JS
│       ├── components/
│       │   ├── Sidebar.svelte
│       │   ├── SearchBar.svelte
│       │   ├── ProjectList.svelte
│       │   ├── ProjectForm.svelte
│       │   ├── ProjectDetail.svelte
│       │   └── Notification.svelte
│       ├── types/
│       │   └── index.ts          # Interfaces TypeScript
│       └── utils/
│           └── format.ts         # Utilidades de formato
│
├── src-tauri/                    # Backend Rust
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/
│   │   └── default.json          # Permisos Tauri v2
│   └── src/
│       ├── main.rs               # Punto de entrada
│       ├── lib.rs                # Configuración de la app
│       ├── models/
│       │   ├── mod.rs
│       │   └── project.rs        # Structs Project, CreateProject, etc.
│       ├── database/
│       │   ├── mod.rs            # Conexión SQLite (Mutex<Connection>)
│       │   └── migrations.rs     # Migraciones SQL versionadas
│       ├── repositories/
│       │   ├── mod.rs
│       │   └── project_repository.rs  # CRUD contra SQLite
│       ├── services/
│       │   ├── mod.rs
│       │   └── project_service.rs     # Lógica de negocio
│       ├── commands/
│       │   ├── mod.rs
│       │   ├── project_commands.rs    # Comandos Tauri CRUD
│       │   └── map_commands.rs        # Comandos Tauri mapa/util
│       ├── gis/
│       │   └── mod.rs            # Utilidades geo (distancias)
│       └── config/
│           └── mod.rs            # AppConfig (rutas de datos)
│
├── data/                         # Datos de la aplicación
│   ├── maps/                     # Archivos .mbtiles offline
│   ├── projects/                 # Archivos de proyecto
│   ├── thumbnails/               # Miniaturas
│   ├── exports/                  # Exportaciones futuras
│   └── config/                   # Configuración adicional
│
├── package.json
├── svelte.config.js
├── vite.config.js
└── tsconfig.json
```

---

## Arquitectura

### Comunicación Frontend ↔ Backend

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (SvelteKit)                   │
│                                                          │
│  Componente ──→ Store ──→ API (invoke) ──→ Tauri IPC    │
│       ↑              ↓                                   │
│       └──── Store actualizada ←─── Response              │
└────────────────────────────────┬────────────────────────┘
                                 │ invoke("command", args)
                                 ↓
┌─────────────────────────────────────────────────────────┐
│                   Backend (Tauri/Rust)                    │
│                                                          │
│  command_rs ──→ service ──→ repository ──→ database     │
│      ↑                             ↓                     │
│      └──── Result<T, String> ←─────┘                     │
└─────────────────────────────────────────────────────────┘
```

### Principios aplicados

- **Separación de capas**: UI (Svelte) → API (invoke) → Commands → Services → Repositories → Database
- **Inversión de dependencias**: Services dependen de abstracciones (Database), no de implementaciones concretas
- **Responsabilidad única**: Cada módulo tiene una responsabilidad bien definida
- **State management**: Stores Svelte como única fuente de verdad del lado frontend

---

## Dependencias

### Rust (src-tauri/Cargo.toml)

| Crate | Propósito |
|-------|-----------|
| `tauri` v2 | Framework de escritorio |
| `tauri-plugin-opener` | Abrir archivos con app externa |
| `tauri-plugin-dialog` | Diálogos de archivo nativos |
| `tauri-plugin-fs` | Acceso a sistema de archivos |
| `rusqlite` (bundled) | SQLite embebido |
| `serde` / `serde_json` | Serialización |
| `chrono` | Manejo de fechas |
| `uuid` | IDs únicos para proyectos |
| `geo` | Cálculos geográficos (distancias) |
| `thiserror` | Manejo de errores |
| `env_logger` + `log` | Logging |

### Frontend (package.json)

| Paquete | Propósito |
|---------|-----------|
| `maplibre-gl` | Renderizado de mapas |
| `@tauri-apps/api` | IPC con Rust |
| `@tauri-apps/plugin-dialog` | Diálogos nativos |
| `@tauri-apps/plugin-fs` | FS nativo |
| `@tauri-apps/plugin-opener` | Abrir archivos |
| `tailwindcss` v4 | Estilos utilitarios |
| `@tailwindcss/vite` | Plugin Vite para Tailwind |

---

## SQLite — Esquema inicial

### Tabla `projects`

```sql
CREATE TABLE projects (
    id               TEXT PRIMARY KEY,
    nombre           TEXT NOT NULL,
    descripcion      TEXT,
    cliente          TEXT,
    fecha_creacion   TEXT NOT NULL,
    fecha_actualizacion TEXT NOT NULL,
    latitud          REAL,
    longitud         REAL,
    direccion        TEXT,
    colindante_norte TEXT,
    colindante_sur   TEXT,
    colindante_este  TEXT,
    colindante_oeste TEXT,
    ruta_archivo     TEXT,
    miniatura        TEXT,
    etiquetas        TEXT,
    estado           TEXT DEFAULT 'activo'
);
```

### FTS5 para búsqueda

```sql
CREATE VIRTUAL TABLE projects_fts USING fts5(
    project_id UNINDEXED, nombre, descripcion, cliente, direccion, etiquetas,
    content='projects', content_rowid='rowid'
);
```

Triggers `INSERT`/`UPDATE`/`DELETE` mantienen el índice FTS sincronizado automáticamente.

### Índices

```sql
CREATE INDEX idx_projects_lat_lon ON projects(latitud, longitud);
CREATE INDEX idx_projects_estado ON projects(estado);
CREATE INDEX idx_projects_fecha  ON projects(fecha_actualizacion);
```

### Tablas auxiliares

- `_migrations` — Control de versiones de migraciones
- `map_sources` — Registro de mapas offline disponibles
- `bookmarks` — Ubicaciones guardadas del mapa

---

## Comandos Tauri

| Comando | Descripción |
|---------|-------------|
| `create_project` | Crear nuevo proyecto |
| `get_project` | Obtener proyecto por ID |
| `search_projects` | Buscar proyectos (FTS5 + filtros) |
| `update_project` | Actualizar proyecto existente |
| `delete_project` | Eliminar proyecto |
| `list_projects` | Listar resumen de proyectos |
| `get_map_markers` | Obtener proyectos con coordenadas |
| `open_file_with_app` | Abrir archivo con app del sistema |
| `get_project_count` | Contar proyectos |
| `get_db_stats` | Estadísticas de la base de datos |

---

## Stores Svelte

| Store | Propósito |
|-------|-----------|
| `projects.ts` | `projects`, `currentProject`, `searchFilter`, acciones CRUD |
| `map.ts` | `mapStyle`, `mapCenter`, `mapZoom`, `selectedMarkerId`, `measurementMode` |
| `ui.ts` | `sidebarOpen`, `showProjectForm`, `showProjectDetail`, `notification` |

---

## Roadmap técnico

### MVP (v0.1.0) — Actual

- [x] Visualización de mapa offline (MBTiles)
- [x] Cambio mapa offline/online
- [x] Navegación fluida del mapa
- [x] CRUD de proyectos (crear, editar, eliminar)
- [x] Búsqueda instantánea con FTS5
- [x] Asociar coordenadas geográficas
- [x] Asociar archivos Vectorworks externos
- [x] Abrir archivos desde la app
- [x] Detalles del proyecto al seleccionar punto
- [x] Medición simple de distancias
- [x] Almacenamiento SQLite

### Beta (v0.2.0)

- [ ] Clustering de marcadores en mapa
- [ ] Miniaturas de proyectos
- [ ] Importación directa de archivos Vectorworks
- [ ] Filtros avanzados (por estado, etiquetas, fechas)
- [ ] Exportar lista de proyectos a CSV
- [ ] Temas claro/oscuro
- [ ] Barra de estado con info de la BD
- [ ] Atajos de teclado
- [ ] Soporte para múltiples mapas offline intercambiables

### v1.0.0

- [ ] Exportación a PDF (fichas de proyecto)
- [ ] Exportación a imagen del mapa con proyectos
- [ ] Capas GeoJSON personalizadas (zonificación, lotes, etc.)
- [ ] Edición de geometrías en mapa (polígonos, líneas)
- [ ] Integración con GDAL para formatos GIS
- [ ] Catálogo de mapas múltiples con metadatos
- [ ] Historial de cambios por proyecto
- [ ] Sistema de plugins

### Futuro (post v1.0)

- [ ] Integración con ArcGIS
- [ ] Integración con datos municipales de Cochabamba
- [ ] Servidor de mapas local (TileServer GL)
- [ ] Sincronización entre equipos
- [ ] Visualización 3D del terreno
- [ ] App móvil complementaria (campo)

---

## Desarrollo

```bash
# Instalar dependencias
pnpm install

# Iniciar en modo desarrollo
pnpm tauri dev

# Compilar frontend
pnpm build

# Compilar Rust (sin abrir UI)
cd src-tauri && cargo check

# Verificar TypeScript
pnpm check
```
