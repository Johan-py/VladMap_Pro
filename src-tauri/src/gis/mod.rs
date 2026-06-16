mod mbtiles;

pub use mbtiles::*;

use std::path::Path;
use std::fs;

pub fn find_mbtiles_files(maps_dir: &Path) -> Result<Vec<String>, String> {
    if !maps_dir.exists() {
        return Ok(Vec::new());
    }

    let mut files = Vec::new();

    let entries = fs::read_dir(maps_dir)
        .map_err(|e| format!("Error al leer directorio de mapas: {e}"))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map_or(false, |ext| ext == "mbtiles" || ext == "sqlite" || ext == "db") {
            if let Ok(reader) = MbtilesReader::open(&path) {
                if reader.tile_count().unwrap_or(0) > 0 {
                    files.push(path.to_string_lossy().to_string());
                }
            }
        }
    }

    files.sort();
    Ok(files)
}

pub fn encode_tile_base64(tile_data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(tile_data)
}
