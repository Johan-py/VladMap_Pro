use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivoVector {
    pub id: String,
    pub ruta_archivo: Option<String>,
    pub fecha_creacion: String,
    pub fecha_ultima_actualizacion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Colindante {
    pub id: String,
    pub nombre: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Punto {
    pub num_punto: Option<i32>,
    pub latitud: Option<f64>,
    pub longitud: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DibujoMapa {
    pub id: String,
    pub puntos: Vec<Punto>,
    pub colindantes: Vec<Colindante>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProyectoVlasMap {
    pub id: String,
    pub nombre_proyecto: Option<String>,
    pub dibujo_mapa: Vec<DibujoMapa>,
    pub archivo_vector: Vec<ArchivoVector>,
}

// -- Create / Update --

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProyecto {
    pub nombre_proyecto: Option<String>,
    pub dibujo_mapa: Vec<CreateDibujoMapa>,
    pub archivo_vector: Vec<CreateArchivoVector>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDibujoMapa {
    pub id: Option<String>,
    pub puntos: Vec<Punto>,
    pub colindantes: Vec<CreateColindante>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateColindante {
    pub id: Option<String>,
    pub nombre: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateArchivoVector {
    pub id: Option<String>,
    pub ruta_archivo: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProyecto {
    pub id: String,
    pub nombre_proyecto: Option<String>,
    pub dibujo_mapa: Option<Vec<CreateDibujoMapa>>,
    pub archivo_vector: Option<Vec<CreateArchivoVector>>,
}

// -- List / Marker views --

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProyectoResumen {
    pub id: String,
    pub nombre_proyecto: Option<String>,
    pub num_dibujos: i64,
    pub num_archivos: i64,
    pub primer_punto: Option<Punto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProyectoMarker {
    pub id: String,
    pub nombre_proyecto: Option<String>,
    pub latitud: f64,
    pub longitud: f64,
}
    