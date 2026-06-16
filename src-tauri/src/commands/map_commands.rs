use serde::{Deserialize, Serialize};
use tauri::State;

use crate::config::AppConfig;
use crate::gis::{self, MbtilesReader, MbtilesMetadata};

#[derive(Debug, Serialize, Deserialize)]
pub struct MapInfo {
    pub path: String,
    pub name: String,
    pub metadata: MbtilesMetadata,
    pub tile_count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MapConfig {
    pub center: [f64; 2],
    pub zoom: f64,
    pub min_zoom: f64,
    pub max_zoom: f64,
}

#[tauri::command]
pub fn get_available_maps(config: State<'_, AppConfig>) -> Result<Vec<MapInfo>, String> {
    let mut search_dirs = vec![config.maps_dir.clone()];

    if let Ok(cwd) = std::env::current_dir() {
        let dev_dir = cwd.join("data").join("maps");
        if dev_dir != config.maps_dir && dev_dir.exists() {
            search_dirs.push(dev_dir);
        }
    }

    let mut seen = std::collections::HashSet::new();
    let mut maps = Vec::new();

    for dir in &search_dirs {
        let paths = gis::find_mbtiles_files(dir)?;
        for path in paths {
            if seen.contains(&path) {
                continue;
            }
            seen.insert(path.clone());

            let reader = MbtilesReader::open(std::path::Path::new(&path))
                .map_err(|e| format!("Error al abrir {path}: {e}"))?;

            let tile_count = reader.tile_count().unwrap_or(0);
            let name = reader
                .metadata
                .name
                .clone()
                .unwrap_or_else(|| {
                    std::path::Path::new(&path)
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Desconocido".to_string())
                });

            maps.push(MapInfo {
                path,
                name,
                metadata: reader.metadata.clone(),
                tile_count,
            });
        }
    }

    Ok(maps)
}

#[tauri::command]
pub fn get_map_metadata(path: String) -> Result<MbtilesMetadata, String> {
    let reader = MbtilesReader::open(std::path::Path::new(&path))?;
    Ok(reader.metadata.clone())
}

#[tauri::command]
pub fn get_tile(path: String, z: u8, x: u32, y: u32) -> Result<String, String> {
    let reader = MbtilesReader::open(std::path::Path::new(&path))?;
    let tile_data = reader.get_tile(z, x, y)?;
    let encoded = gis::encode_tile_base64(&tile_data);
    Ok(encoded)
}

#[tauri::command]
pub fn get_map_config(path: String) -> Result<MapConfig, String> {
    let reader = MbtilesReader::open(std::path::Path::new(&path))?;

    let default_center: [f64; 2] = [-66.1568, -17.3895];
    let default_zoom = 13.0;

    let (center, zoom) = if let Some(ref center_str) = reader.metadata.center {
        let parts: Vec<f64> = center_str
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        if parts.len() >= 2 {
            let c = [parts[0], parts[1]];
            let z = parts.get(2).copied().unwrap_or(default_zoom);
            (c, z)
        } else {
            (default_center, default_zoom)
        }
    } else {
        (default_center, default_zoom)
    };

    let min_zoom = reader.metadata.minzoom.unwrap_or(2) as f64;
    let max_zoom = reader.metadata.maxzoom.unwrap_or(18) as f64;

    Ok(MapConfig {
        center,
        zoom,
        min_zoom,
        max_zoom,
    })
}
