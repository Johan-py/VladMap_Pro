use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub nombre: String,
    pub descripcion: Option<String>,
    pub cliente: Option<String>,
    pub fecha_creacion: String,
    pub fecha_actualizacion: String,
    pub latitud: Option<f64>,
    pub longitud: Option<f64>,
    pub direccion: Option<String>,
    pub colindante_norte: Option<String>,
    pub colindante_sur: Option<String>,
    pub colindante_este: Option<String>,
    pub colindante_oeste: Option<String>,
    pub ruta_archivo: Option<String>,
    pub miniatura: Option<String>,
    pub etiquetas: Option<String>,
    pub estado: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProject {
    pub nombre: String,
    pub descripcion: Option<String>,
    pub cliente: Option<String>,
    pub latitud: Option<f64>,
    pub longitud: Option<f64>,
    pub direccion: Option<String>,
    pub colindante_norte: Option<String>,
    pub colindante_sur: Option<String>,
    pub colindante_este: Option<String>,
    pub colindante_oeste: Option<String>,
    pub ruta_archivo: Option<String>,
    pub etiquetas: Option<String>,
    pub estado: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProject {
    pub id: String,
    pub nombre: Option<String>,
    pub descripcion: Option<String>,
    pub cliente: Option<String>,
    pub latitud: Option<f64>,
    pub longitud: Option<f64>,
    pub direccion: Option<String>,
    pub colindante_norte: Option<String>,
    pub colindante_sur: Option<String>,
    pub colindante_este: Option<String>,
    pub colindante_oeste: Option<String>,
    pub ruta_archivo: Option<String>,
    pub etiquetas: Option<String>,
    pub estado: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectFilter {
    pub query: Option<String>,
    pub estado: Option<String>,
    pub etiquetas: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub nombre: String,
    pub cliente: Option<String>,
    pub latitud: Option<f64>,
    pub longitud: Option<f64>,
    pub direccion: Option<String>,
    pub estado: Option<String>,
    pub fecha_actualizacion: String,
}
