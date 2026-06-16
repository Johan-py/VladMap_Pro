import maplibregl from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";
import { invoke } from "@tauri-apps/api/core";

const COCHABAMBA_CENTER: [number, number] = [-66.1568, -17.3895];
const DEFAULT_ZOOM = 13;

export type MapMode = "offline" | "online";
export type TileFormat = "png" | "pbf" | "jpg" | "jpeg";

export interface MapConfig {
  container: HTMLElement;
  center?: [number, number];
  zoom?: number;
  mode?: MapMode;
  mbTilesPath?: string;
  minZoom?: number;
  maxZoom?: number;
  tileFormat?: TileFormat;
  vectorLayers?: string[];
}

let currentTilePath: string | null = null;
let currentTileFormat: TileFormat = "png";

export function setTilePath(path: string | null, format?: TileFormat) {
  currentTilePath = path;
  if (format) currentTileFormat = format;
}

function decodeBase64(base64: string): Uint8Array {
  const binaryStr = atob(base64);
  const bytes = new Uint8Array(binaryStr.length);
  for (let i = 0; i < binaryStr.length; i++) {
    bytes[i] = binaryStr.charCodeAt(i);
  }
  return bytes;
}

maplibregl.addProtocol("mbtiles", async (params) => {
  if (!currentTilePath) {
    throw new Error("No hay fuente MBTiles configurada");
  }

  const match = params.url.match(/mbtiles:\/\/(\d+)\/(\d+)\/(\d+)\.\w+/);
  if (!match) throw new Error(`URL inválida: ${params.url}`);

  const z = parseInt(match[1], 10);
  const x = parseInt(match[2], 10);
  const y = parseInt(match[3], 10);

  const base64 = await invoke<string>("get_tile", {
    path: currentTilePath,
    z,
    x,
    y,
  });

  const bytes = decodeBase64(base64);

  if (params.type === "arrayBuffer") {
    return { data: bytes.buffer as ArrayBuffer };
  }

  const mime = currentTileFormat === "jpg" || currentTileFormat === "jpeg" ? "image/jpeg" : "image/png";
  const blob = new Blob([bytes], { type: mime });
  const imageBitmap = await createImageBitmap(blob);
  return { data: imageBitmap };
});

export function createOfflineStyle(format: TileFormat, vectorLayers?: string[]): maplibregl.StyleSpecification {
  const ext = format === "pbf" ? "pbf" : "png";

  if (format === "pbf") {
    const layers: maplibregl.LayerSpecification[] = (vectorLayers ?? ["osm"]).map((layerId) => ({
      id: `layer-${layerId}`, 
      type: "fill",
      source: "offline",
      "source-layer": layerId,
      paint: {
        "fill-color": "#e8e8e8",
        "fill-outline-color": "#cccccc",
      },
    }));

    const lineLayers: maplibregl.LayerSpecification[] = (vectorLayers ?? ["osm"]).map((layerId) => ({
      id: `layer-${layerId}-line`,
      type: "line" as const,
      source: "offline",
      "source-layer": layerId,
      paint: {
        "line-color": "#999999",
        "line-width": 0.5,
      },
    }));
    layers.push(...lineLayers);

    return {
      version: 8,
      sources: {
        offline: {
          type: "vector",
          tiles: [`mbtiles://{z}/{x}/{y}.${ext}`],
          minzoom: 0,
          maxzoom: 22,
          attribution: "VladMap_Pro — Mapa Offline",
        },
      },
      layers,
      glyphs: "https://fonts.openmaptiles.org/{fontstack}/{range}.pbf",
    };
  }

  return {
    version: 8,
    sources: {
      offline: {
        type: "raster",
        tiles: [`mbtiles://{z}/{x}/{y}.${ext}`],
        tileSize: 256,
        attribution: "VladMap_Pro — Mapa Offline",
      },
    },
    layers: [
      {
        id: "offline-layer",
        type: "raster",
        source: "offline",
      },
    ],
  };
}

export function createOnlineStyle(): maplibregl.StyleSpecification {
  return {
    version: 8,
    sources: {
      osm: {
        type: "raster",
        tiles: [
          "https://tile.openstreetmap.org/{z}/{x}/{y}.png",
        ],
        tileSize: 256,
        attribution: "&copy; <a href='https://www.openstreetmap.org/copyright'>OpenStreetMap</a> contributors",
      },
    },
    layers: [
      {
        id: "osm-layer",
        type: "raster",
        source: "osm",
      },
    ],
  };
}

export function createMap(config: MapConfig): maplibregl.Map {
  const format = config.tileFormat ?? "png";
  if (config.mbTilesPath) {
    setTilePath(config.mbTilesPath, format);
  }

  const style = config.mode === "online"
    ? createOnlineStyle()
    : createOfflineStyle(format, config.vectorLayers);

  const map = new maplibregl.Map({
    container: config.container,
    style,
    center: config.center ?? COCHABAMBA_CENTER,
    zoom: config.zoom ?? DEFAULT_ZOOM,
    minZoom: config.minZoom ?? 2,
    maxZoom: config.maxZoom ?? 22,
    attributionControl: false,
    fadeDuration: 0,
  });

  map.addControl(new maplibregl.NavigationControl(), "top-right");
  map.addControl(new maplibregl.ScaleControl({ unit: "metric" }), "bottom-left");

  return map;
}

export function destroyMap(map: maplibregl.Map | null) {
  map?.remove();
}
