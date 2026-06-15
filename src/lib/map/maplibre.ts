import maplibregl from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";

const COCHABAMBA_CENTER: [number, number] = [-66.1568, -17.3895];
const DEFAULT_ZOOM = 13;
const MAPTILER_KEY = "get_your_key_at_maptiler.com";

export type MapMode = "offline" | "online";

export interface MapConfig {
  container: HTMLElement;
  center?: [number, number];
  zoom?: number;
  mode?: MapMode;
  mbTilesUrl?: string;
}

export function createMap(config: MapConfig): maplibregl.Map {
  const style = getStyle(config.mode ?? "offline", config.mbTilesUrl);

  const map = new maplibregl.Map({
    container: config.container,
    style,
    center: config.center ?? COCHABAMBA_CENTER,
    zoom: config.zoom ?? DEFAULT_ZOOM,
    attributionControl: false,
  });

  map.addControl(new maplibregl.NavigationControl(), "top-right");
  map.addControl(new maplibregl.ScaleControl({ unit: "metric" }), "bottom-left");

  return map;
}

export function getStyle(
  mode: MapMode,
  mbTilesUrl?: string
): string | maplibregl.StyleSpecification {
  if (mode === "online") {
    return {
      version: 8,
      sources: {
        osm: {
          type: "raster",
          tiles: [
            `https://api.maptiler.com/maps/streets-v2/{z}/{x}/{y}.png?key=${MAPTILER_KEY}`,
          ],
          tileSize: 256,
          attribution:
            "&copy; <a href='https://www.maptiler.com/'>MapTiler</a> &copy; <a href='https://www.openstreetmap.org/copyright'>OSM</a>",
        },
      },
      layers: [
        {
          id: "osm",
          type: "raster",
          source: "osm",
        },
      ],
    };
  }

  // Offline mode using MBTiles
  if (mbTilesUrl) {
    return {
      version: 8,
      sources: {
        offline: {
          type: "raster",
          tiles: [`${mbTilesUrl}/{z}/{x}/{y}.png`],
          tileSize: 256,
          attribution: "VladMap_Pro — Mapa Offline",
        },
      },
      layers: [
        {
          id: "offline",
          type: "raster",
          source: "offline",
        },
      ],
    };
  }

  // Fallback: minimal offline style
  return {
    version: 8,
    sources: {},
    layers: [],
  };
}

export function addProjectMarkers(
  map: maplibregl.Map,
  projects: Array<{
    id: string;
    nombre: string;
    latitud: number;
    longitud: number;
    estado?: string | null;
  }>,
  onClick?: (id: string) => void
) {
  const features: GeoJSON.Feature[] = projects.map((p) => ({
    type: "Feature",
    geometry: {
      type: "Point",
      coordinates: [p.longitud, p.latitud],
    },
    properties: {
      id: p.id,
      nombre: p.nombre,
      estado: p.estado ?? "activo",
    },
  }));

  const source = map.getSource("projects") as maplibregl.GeoJSONSource;
  if (source) {
    source.setData({ type: "FeatureCollection", features });
    return;
  }

  map.addSource("projects", {
    type: "geojson",
    data: { type: "FeatureCollection", features },
    cluster: true,
    clusterMaxZoom: 14,
    clusterRadius: 50,
  });

  map.addLayer({
    id: "clusters",
    type: "circle",
    source: "projects",
    filter: ["has", "point_count"],
    paint: {
      "circle-color": "#3b82f6",
      "circle-radius": ["step", ["get", "point_count"], 20, 10, 30, 50, 40],
      "circle-opacity": 0.7,
      "circle-stroke-width": 2,
      "circle-stroke-color": "#fff",
    },
  });

  map.addLayer({
    id: "cluster-count",
    type: "symbol",
    source: "projects",
    filter: ["has", "point_count"],
    layout: {
      "text-field": "{point_count_abbreviated}",
      "text-font": ["DIN Offc Pro Medium", "Arial Unicode MS Bold"],
      "text-size": 12,
    },
    paint: {
      "text-color": "#ffffff",
    },
  });

  map.addLayer({
    id: "unclustered-point",
    type: "circle",
    source: "projects",
    filter: ["!", ["has", "point_count"]],
    paint: {
      "circle-color": [
        "match",
        ["get", "estado"],
        "activo",
        "#22c55e",
        "finalizado",
        "#3b82f6",
        "pausado",
        "#f59e0b",
        "#6b7280",
      ],
      "circle-radius": 8,
      "circle-stroke-width": 2,
      "circle-stroke-color": "#fff",
      "circle-opacity": 0.9,
    },
  });

  map.on("click", "unclustered-point", (e) => {
    const feature = e.features?.[0];
    if (feature?.properties?.id && onClick) {
      onClick(feature.properties.id as string);
    }
  });

  map.on("click", "clusters", (e) => {
    const feature = e.features?.[0];
    if (feature) {
      const clusterId = feature.properties?.cluster_id;
      const source = map.getSource("projects") as maplibregl.GeoJSONSource;
      source.getClusterExpansionZoom(clusterId, (err, zoom) => {
        if (!err && feature.geometry?.type === "Point") {
          map.easeTo({
            center: feature.geometry.coordinates as [number, number],
            zoom: zoom + 1,
          });
        }
      });
    }
  });

  map.on("mouseenter", "unclustered-point", () => {
    map.getCanvas().style.cursor = "pointer";
  });
  map.on("mouseleave", "unclustered-point", () => {
    map.getCanvas().style.cursor = "";
  });
}

export function removeProjectMarkers(map: maplibregl.Map) {
  ["clusters", "cluster-count", "unclustered-point"].forEach((id) => {
    if (map.getLayer(id)) map.removeLayer(id);
  });
  if (map.getSource("projects")) map.removeSource("projects");
}

export function addMeasurementLayer(
  map: maplibregl.Map,
  points: Array<{ lat: number; lng: number }>
) {
  removeMeasurementLayer(map);

  if (points.length < 1) return;

  const coords: [number, number][] = points.map((p) => [p.lng, p.lat]);

  map.addSource("measurement", {
    type: "geojson",
    data: {
      type: "FeatureCollection",
      features: [
        {
          type: "Feature",
          geometry: { type: "LineString", coordinates: coords },
          properties: {},
        },
        ...points.map((p, i) => ({
          type: "Feature" as const,
          geometry: { type: "Point" as const, coordinates: [p.lng, p.lat] },
          properties: { index: i },
        })),
      ],
    },
  });

  map.addLayer({
    id: "measurement-line",
    type: "line",
    source: "measurement",
    paint: {
      "line-color": "#ef4444",
      "line-width": 3,
      "line-dasharray": [2, 2],
    },
  });

  map.addLayer({
    id: "measurement-points",
    type: "circle",
    source: "measurement",
    filter: ["!", ["has", "index"]],
    paint: {
      "circle-color": "#ef4444",
      "circle-radius": 6,
      "circle-stroke-width": 2,
      "circle-stroke-color": "#fff",
    },
  });
}

export function removeMeasurementLayer(map: maplibregl.Map) {
  if (map.getLayer("measurement-line")) map.removeLayer("measurement-line");
  if (map.getLayer("measurement-points")) map.removeLayer("measurement-points");
  if (map.getSource("measurement")) map.removeSource("measurement");
}
