# VladMap_Pro — Documentación Completa

## 📋 Descripción General

VladMap_Pro es una aplicación de escritorio para visualización de mapas offline/online, construida con **Tauri v2** (Rust) + **SvelteKit 5** + **TypeScript**. Está diseñada para trabajar con archivos de mapas en formato **MBTiles** (SQLite) y soporta tres fuentes de mapas: offline (archivos locales), OpenStreetMap y Google Maps. Orientada a la zona de Cochabamba, Bolivia.

---

## 🏗️ Stack Tecnológico

| Capa | Tecnología | Versión |
|------|-----------|---------|
| Frontend | SvelteKit | ^2.9.0 |
| UI | Svelte | ^5.0.0 |
| Tipado | TypeScript | ~5.6.2 |
| Estilos | Tailwind CSS | ^4 |
| Mapas Offline | MapLibre GL JS | ^4 |
| Mapas Online | Google Maps API | — |
| Desktop | Tauri | ^2 |
| Backend | Rust | 2021 edition |
| BD Mapas | SQLite (rusqlite) | 0.32 |
| Build | Vite | ^6.0.3 |
| Paquetes | pnpm | — |

---

## 📁 Estructura del Proyecto

```
VladMap_Pro/
├── .env                          # Variables de entorno (API keys)
├── package.json                  # Dependencias frontend + scripts
├── pnpm-lock.yaml                # Lockfile pnpm
├── pnpm-workspace.yaml           # Config workspace pnpm
├── svelte.config.js              # Config SvelteKit (adapter-static SPA)
├── tsconfig.json                 # Config TypeScript
├── vite.config.js                # Config Vite (puerto 1420, HMR 1421)
├── README.md                     # Documentación de diseño + roadmap
│
├── src/                          # 🟢 FRONTEND (SvelteKit)
│   ├── app.html                  # Template HTML raíz (lang="es-BO")
│   ├── app.css                   # Estilos globales (Tailwind v4)
│   ├── routes/
│   │   ├── +layout.svelte        # Layout raíz (flex + Notification)
│   │   ├── +layout.ts            # SSR desactivado (SPA mode)
│   │   └── +page.svelte          # Página única: UI del mapa
│   └── lib/
│       ├── components/
│       │   └── Notification.svelte   # Toast de notificaciones
│       ├── map/
│       │   ├── maplibre.ts           # Motor MapLibre (offline/OSM)
│       │   └── google-maps.ts        # Integración Google Maps
│       ├── stores/
│       │   ├── map.ts            # Stores reactivos del mapa
│       │   └── ui.ts             # Store de notificaciones UI
│       ├── types/
│       │   └── index.ts          # Interfaces TypeScript
│       └── utils/
│           └── format.ts         # Utilidades (fechas, distancias)
│
├── src-tauri/                    # 🔵 BACKEND (Rust/Tauri)
│   ├── Cargo.toml                # Dependencias Rust
│   ├── tauri.conf.json           # Config app Tauri v2
│   ├── build.rs                  # Build script Tauri
│   ├── capabilities/
│   │   └── default.json          # Permisos Tauri v2
│   ├── icons/                    # Íconos de la app
│   └── src/
│       ├── main.rs               # Entry point
│       ├── lib.rs                # Bootstrap: plugins, setup, commands
│       ├── commands/
│       │   ├── mod.rs            # Re-exporta comandos
│       │   └── map_commands.rs   # Handlers de comandos Tauri
│       ├── config/
│       │   └── mod.rs            # AppConfig (rutas de datos)
│       └── gis/
│           ├── mod.rs            # find_mbtiles_files(), encode_tile_base64()
│           └── mbtiles.rs        # Lector MBTiles (SQLite)
│
├── static/                       # Assets estáticos (favicon, logos)
├── build/                        # Frontend compilado (para Tauri)
├── data/                         # 📂 Datos de la aplicación
│   ├── config/                   # Configuración futura
│   ├── maps/                     # 📥 Colocar archivos .mbtiles aquí
│   ├── projects/                 # Proyectos futuros
│   ├── exports/                  # Exportaciones futuras
│   └── thumbnails/               # Miniaturas futuras
│
├── .svelte-kit/                  # Cache de SvelteKit
├── .vscode/
│   ├── extensions.json           # Extensiones recomendadas
│   └── settings.json             # Config editor
└── node_modules/                 # Dependencias JS
```

---

## 🧠 Arquitectura

### Diagrama General

```
┌─────────────────────────────────────────────────────────────────────┐
│                    FRONTEND (SvelteKit + TypeScript)                  │
│                                                                       │
│  +page.svelte ─── UI Principal (selector de fuente, mapa, barra)     │
│     ├── maplibre.ts    ─── MapLibre GL JS (offline .mbtiles / OSM)   │
│     ├── google-maps.ts ─── Google Maps API (requiere API key)        │
│     ├── stores/map.ts  ─── Estado reactivo del mapa                  │
│     ├── stores/ui.ts   ─── Estado de notificaciones                  │
│     └── invoke()       ─── Llamadas IPC al backend Rust              │
│                                                                       │
└────────────────────────┬──────────────────────────────────────────────┘
                         │ Tauri IPC Bridge
                         │ invoke("comando", args)
                         ▼
┌─────────────────────────────────────────────────────────────────────┐
│                    BACKEND (Rust/Tauri)                                │
│                                                                       │
│  lib.rs ─── Configuración, plugins, registro de comandos              │
│    ├── commands/map_commands.rs ─── 4 comandos Tauri                 │
│    ├── gis/mbtiles.rs ─── Lector de archivos .mbtiles (SQLite)      │
│    ├── gis/mod.rs     ─── Búsqueda de archivos + codificación base64│
│    └── config/mod.rs  ─── Gestión de directorios de datos            │
│                                                                       │
└─────────────────────────────────────────────────────────────────────┘
```

### Flujo de Comunicación

1. El usuario interactúa con la UI en Svelte
2. El componente llama a `invoke("comando", args)` desde `@tauri-apps/api/core`
3. Tauri enruta la llamada al comando Rust registrado
4. El comando Rust procesa (lee archivos, consulta SQLite, etc.)
5. El resultado se serializa como JSON (vía serde) y se devuelve al frontend
6. El frontend actualiza los stores de Svelte, lo que dispara renders reactivos

---

## 📦 Módulos Frontend (src/)

| Archivo | Responsabilidad |
|---------|----------------|
| `routes/+page.svelte` | Página principal: contenedor del mapa, selector de fuente (offline/OSM/Google), estados de carga/error, barra de coordenadas, selector de mapas offline. Maneja ciclo de vida (onMount/onDestroy) para inicializar/destruir mapas. |
| `routes/+layout.svelte` | Layout raíz: contenedor flex full-screen + componente Notification. |
| `routes/+layout.ts` | Desactiva SSR (`export const ssr = false`). |
| `lib/map/maplibre.ts` | **Motor de mapas principal.** Define un protocolo personalizado `mbtiles://` que intercepta peticiones de tiles y las trae desde Rust vía IPC. Funciones: `createMap()`, `destroyMap()`, `createOfflineStyle()`, `createOnlineStyle()`, `setTilePath()`. Soporta tiles raster (PNG/JPG) y vectoriales (PBF). |
| `lib/map/google-maps.ts` | Carga dinámica de Google Maps JS API mediante `@googlemaps/js-api-loader`. Funciones: `createGoogleMap()`, `destroyGoogleMap()`. |
| `lib/stores/map.ts` | Stores Svelte writables: `mapSource`, `mapCenter`, `mapZoom`, `mapLoaded`, `cursorCoords`, `cursorZoom`, `availableMaps`, `currentMapPath`, `currentMapConfig`, `mapError`. |
| `lib/stores/ui.ts` | Store `notification` con auto-dismiss (3s). Función `notify()` helper. |
| `lib/types/index.ts` | Interfaces: `MapInfo`, `MapMetadata`, `MapConfig`, `CursorCoords`, `MapSource`. |
| `lib/utils/format.ts` | Utilidades: `formatDate()`, `formatDistance()`, `truncate()`, `tagsToArray()`. |
| `lib/components/Notification.svelte` | Toast fijo abajo-derecha, color por tipo (success=verde, error=rojo, info=azul). |

---

## ⚙️ Módulos Backend (src-tauri/src/)

| Archivo | Responsabilidad |
|---------|----------------|
| `main.rs` | Punto de entrada. Llama a `vladmap_pro_lib::run()`. Atributo Windows subsystem para release. |
| `lib.rs` | Bootstrap: crea builder de Tauri, registra plugins (opener, dialog, fs), ejecuta `setup()` para inicializar `AppConfig` y crear directorios de datos, registra comandos via `generate_handler![]`, inicia la app. |
| `commands/map_commands.rs` | 4 comandos Tauri (ver sección Comandos IPC). |
| `config/mod.rs` | `AppConfig` con rutas `data_dir` y `maps_dir`. `ensure_dirs()` los crea. Usa `app_data_dir()` de Tauri. |
| `gis/mbtiles.rs` | **Lector MBTiles.** Abre SQLite con rusqlite. Configura modo WAL, busy timeout, pragma read-only. Lee metadata. Maneja TMS (Y-axis flip). Métodos: `get_tile()`, `has_tile()`, `tile_count()`. |
| `gis/mod.rs` | `find_mbtiles_files()` busca archivos .mbtiles/.sqlite/.db en directorio, los abre como MbtilesReader y devuelve los que tienen tiles. `encode_tile_base64()` codifica bytes a base64 para IPC. |

---

## 🔌 Comandos IPC (Tauri Commands)

| Comando | Parámetros | Retorna | Descripción |
|---------|-----------|---------|-------------|
| `get_available_maps` | (ninguno, usa `State<AppConfig>`) | `Vec<MapInfo>` | Escanea `data/maps/` y el directorio de desarrollo. Devuelve ruta, nombre, metadata y tile count de cada mapa válido. |
| `get_map_metadata` | `path: String` | `MbtilesMetadata` | Abre un archivo MBTiles y retorna todos los campos de metadata. |
| `get_tile` | `path: String, z: u8, x: u32, y: u32` | `String` (base64) | Lee un tile de la BD SQLite y lo devuelve en base64 para transporte por IPC. |
| `get_map_config` | `path: String` | `MapConfig { center, zoom, min_zoom, max_zoom }` | Parsea `center`, `minzoom`, `maxzoom` de la metadata con defaults (Cochabamba [-66.1568, -17.3895], zoom 13). |

---

## 🗄️ Esquema de Base de Datos (MBTiles)

Los archivos `.mbtiles` son bases de datos SQLite con este esquema estándar:

```sql
CREATE TABLE metadata (
    name  TEXT,
    value TEXT
);

CREATE TABLE tiles (
    zoom_level  INTEGER,
    tile_column INTEGER,
    tile_row    INTEGER,
    tile_data   BLOB
);

CREATE INDEX tiles_index ON tiles(zoom_level, tile_column, tile_row);
```

---

## 🔧 Cómo Ejecutar

### Desarrollo

```bash
pnpm install               # Instalar dependencias
pnpm tauri dev             # Inicia Vite (puerto 1420) + ventana Tauri con hot-reload
pnpm dev                   # Solo frontend (sin Tauri)
```

### Producción

```bash
pnpm build                 # Compila frontend a build/
pnpm tauri build           # Compila binario nativo Tauri
```

### Verificación

```bash
pnpm check                 # TypeScript / Svelte checking
cd src-tauri && cargo check  # Rust checking
```

---

## 📐 Decisiones de Diseño Clave

1. **Tres fuentes de mapas**: offline (MBTiles), OSM (raster tiles online), Google Maps (requiere API key). Selector en la parte superior central.
2. **Protocolo `mbtiles://` personalizado**: MapLibre intercepta peticiones de tiles y las resuelve vía IPC a Rust en lugar de HTTP. Permite renderizado completamente offline.
3. **Soporte TMS/XYZ**: El lector MBTiles detecta automáticamente si los tiles usan esquema TMS (Y invertido) o XYZ.
4. **Transporte en base64**: Los blobs de tiles se codifican en base64 para IPC, luego se decodifican a `ArrayBuffer` o `ImageBitmap` en el frontend.
5. **SPA-only**: SSR desactivado porque es una app de escritorio.
6. **Enfoque Cochabamba**: Centro predeterminado en Cochabamba (-66.1568, -17.3895), idioma `es-BO`.

---

## 📝 Variables de Entorno (.env)

| Variable | Default | Descripción |
|----------|---------|-------------|
| `VITE_DEFAULT_MAP_MODE` | `offline` | Modo de mapa por defecto |
| `VITE_OSM_MAPTILER_KEY` | (mock) | API key para Maptiler (OSM) |
| `VITE_MAPBOX_TOKEN` | (mock) | Token Mapbox |
| `VITE_GOOGLE_MAPS_API_KEY` | (clave real) | API key de Google Maps |

---

## 🧩 Dependencias Principales

### Frontend (package.json)

- `maplibre-gl` ^4 — Renderizado de mapas WebGL
- `@tauri-apps/api` ^2 — Bridge IPC con Rust
- `@tauri-apps/plugin-dialog` ^2 — Diálogos nativos
- `@tauri-apps/plugin-fs` ^2 — Acceso a filesystem
- `@googlemaps/js-api-loader` ^2.1.1 — Cargador dinámico Google Maps
- `svelte` ^5 — Framework UI
- `tailwindcss` ^4 — Estilos utilitarios

### Backend (Cargo.toml)

- `tauri` 2 — Framework desktop
- `rusqlite` 0.32 (bundled) — SQLite
- `serde` / `serde_json` — Serialización JSON
- `base64` 0.22 — Codificación base64
- `tauri-plugin-opener` 2 — Abrir archivos externos
- `tauri-plugin-dialog` 2 — Diálogos nativos
- `tauri-plugin-fs` 2 — Filesystem nativo
- `tauri-build` 2 — Build script

---

## 🗺️ Próximos Pasos (Planificados)

Funcionalidades documentadas en el README pero **aún no implementadas**:

- **Gestión de proyectos** con base de datos SQLite + FTS5
  - Tabla `projects` con campos: nombre, descripción, cliente, coordenadas, dirección, colindantes, etiquetas, estado
  - Búsqueda full-text con FTS5
- **Comandos Tauri** proyectados: `create_project`, `get_project`, `search_projects`, `update_project`, `delete_project`, `list_projects`, `get_map_markers`, `open_file_with_app`, `get_project_count`, `get_db_stats`
- **Marcadores** en el mapa
- **Exportación** de mapas/datos
- **Tablas adicionales**: `_migrations`, `map_sources`, `bookmarks`

---

## 📜 Historial de Git (Resumen)

| Commit | Descripción |
|--------|-------------|
| `7271ee9` | Creación inicial del proyecto |
| `c714b12` | Integración formato MBTiles |
| `895c8f4` | Conexión OSM y Google Maps API |
| Recientes | Refactor grande: eliminación de módulo de proyectos (tables, services, repositories, commands, components), simplificación a MVP core de mapas |

Estado actual: **MVP temprano** enfocado en visualización de mapas con 3 fuentes. El módulo de proyectos se eliminó en un refactor reciente y está pendiente de reimplementación.
