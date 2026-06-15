use std::path::PathBuf;

pub struct AppConfig {
    pub data_dir: PathBuf,
    pub maps_dir: PathBuf,
    pub projects_dir: PathBuf,
    pub thumbnails_dir: PathBuf,
    pub exports_dir: PathBuf,
    pub db_path: PathBuf,
}

impl AppConfig {
    pub fn new(app_data_dir: PathBuf) -> Self {
        let data_dir = app_data_dir.join("data");
        let maps_dir = data_dir.join("maps");
        let projects_dir = data_dir.join("projects");
        let thumbnails_dir = data_dir.join("thumbnails");
        let exports_dir = data_dir.join("exports");
        let db_path = data_dir.join("vladmap.db");

        AppConfig {
            data_dir,
            maps_dir,
            projects_dir,
            thumbnails_dir,
            exports_dir,
            db_path,
        }
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(&self.maps_dir)?;
        std::fs::create_dir_all(&self.projects_dir)?;
        std::fs::create_dir_all(&self.thumbnails_dir)?;
        std::fs::create_dir_all(&self.exports_dir)?;
        Ok(())
    }
}
