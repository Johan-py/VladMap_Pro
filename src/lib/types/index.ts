export interface MapInfo {
  path: string;
  name: string;
  metadata: MapMetadata;
  tile_count: number;
}

export interface MapMetadata {
  name: string | null;
  format: string | null;
  bounds: string | null;
  center: string | null;
  minzoom: number | null;
  maxzoom: number | null;
  description: string | null;
  attribution: string | null;
  scheme: string | null;
  json: string | null;
}

export interface MapConfig {
  center: [number, number];
  zoom: number;
  min_zoom: number;
  max_zoom: number;
}

export interface CursorCoords {
  lat: number;
  lng: number;
}

export type MapSource = "offline" | "osm" | "google";
