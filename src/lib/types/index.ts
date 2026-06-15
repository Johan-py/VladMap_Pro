export interface Project {
  id: string;
  nombre: string;
  descripcion: string | null;
  cliente: string | null;
  fecha_creacion: string;
  fecha_actualizacion: string;
  latitud: number | null;
  longitud: number | null;
  direccion: string | null;
  colindante_norte: string | null;
  colindante_sur: string | null;
  colindante_este: string | null;
  colindante_oeste: string | null;
  ruta_archivo: string | null;
  miniatura: string | null;
  etiquetas: string | null;
  estado: string | null;
}

export interface ProjectSummary {
  id: string;
  nombre: string;
  cliente: string | null;
  latitud: number | null;
  longitud: number | null;
  direccion: string | null;
  estado: string | null;
  fecha_actualizacion: string;
}

export interface CreateProject {
  nombre: string;
  descripcion?: string | null;
  cliente?: string | null;
  latitud?: number | null;
  longitud?: number | null;
  direccion?: string | null;
  colindante_norte?: string | null;
  colindante_sur?: string | null;
  colindante_este?: string | null;
  colindante_oeste?: string | null;
  ruta_archivo?: string | null;
  etiquetas?: string | null;
  estado?: string | null;
}

export interface UpdateProject {
  id: string;
  nombre?: string | null;
  descripcion?: string | null;
  cliente?: string | null;
  latitud?: number | null;
  longitud?: number | null;
  direccion?: string | null;
  colindante_norte?: string | null;
  colindante_sur?: string | null;
  colindante_este?: string | null;
  colindante_oeste?: string | null;
  ruta_archivo?: string | null;
  etiquetas?: string | null;
  estado?: string | null;
}

export interface ProjectFilter {
  query?: string;
  estado?: string;
  etiquetas?: string;
}

export interface DbStats {
  project_count: number;
  db_size_kb: number;
}

export interface MapMarker {
  id: string;
  nombre: string;
  latitud: number;
  longitud: number;
  cliente: string | null;
  direccion: string | null;
  estado: string | null;
}
