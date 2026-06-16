use std::path::PathBuf;

pub struct AppConfig {
    pub data_dir: PathBuf,
    pub maps_dir: PathBuf,
}

impl AppConfig {
    pub fn new(app_data_dir: PathBuf) -> Self {
        let data_dir = app_data_dir.join("data");
        let maps_dir = data_dir.join("maps");

        AppConfig {
            data_dir,
            maps_dir,
        }
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(&self.maps_dir)?;
        Ok(())
    }
}
