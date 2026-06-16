<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import type maplibregl from "maplibre-gl";
  import { createMap, destroyMap, setTilePath, createOfflineStyle, createOnlineStyle, type MapConfig, type TileFormat } from "$lib/map/maplibre";
  import { invoke } from "@tauri-apps/api/core";
  import { cursorCoords, cursorZoom, mapLoaded, mapZoom, mapStyle, currentMapPath, currentMapConfig, mapError } from "$lib/stores/map";
  import type { MapInfo } from "$lib/types";

  let mapContainer: HTMLDivElement;
  let map: maplibregl.Map;
  let maps: MapInfo[] = [];
  let selectedMapPath: string | null = null;
  let isLoading = true;
  let loadError: string | null = null;

  function getTileFormat(metadata: MapInfo["metadata"]): TileFormat {
    const fmt = metadata.format ?? "png";
    if (fmt === "pbf") return "pbf";
    if (fmt === "jpg" || fmt === "jpeg") return "jpg";
    return "png";
  }

  function getVectorLayers(metadata: MapInfo["metadata"]): string[] | undefined {
    if (metadata.format !== "pbf") return undefined;
    const jsonStr = metadata.json ?? metadata.description;
    if (jsonStr) {
      try {
        const parsed = JSON.parse(jsonStr);
        if (parsed.vector_layers && Array.isArray(parsed.vector_layers)) {
          return parsed.vector_layers.map((l: { id: string }) => l.id);
        }
      } catch {}
    }
    return ["osm"];
  }

  function buildMapConfig(m: MapInfo): MapConfig {
    const tileFormat = getTileFormat(m.metadata);
    return {
      container: mapContainer,
      mode: "offline",
      mbTilesPath: m.path,
      tileFormat,
      vectorLayers: getVectorLayers(m.metadata),
    };
  }

  function applyMapConfig(map: maplibregl.Map, m: MapInfo, config: { center: [number, number]; zoom: number; min_zoom: number; max_zoom: number }) {
    const tileFormat = getTileFormat(m.metadata);
    setTilePath(m.path, tileFormat);
    map.setMinZoom(config.min_zoom);
    map.setMaxZoom(config.max_zoom);
    map.setCenter(config.center);
    map.setZoom(config.zoom);
  }

  async function loadMapInfo(m: MapInfo): Promise<{ center: [number, number]; zoom: number; min_zoom: number; max_zoom: number }> {
    const config = await invoke<{
      center: [number, number];
      zoom: number;
      min_zoom: number;
      max_zoom: number;
    }>("get_map_config", { path: m.path });

    currentMapConfig.set({
      center: config.center,
      zoom: config.zoom,
      min_zoom: config.min_zoom,
      max_zoom: config.max_zoom,
    });

    return config;
  }

  onMount(async () => {
    try {
      const available = await invoke<MapInfo[]>("get_available_maps");
      maps = available;
    } catch (e) {
      loadError = `Error al buscar mapas: ${e}`;
      mapError.set(loadError);
      isLoading = false;
      return;
    }

    if (maps.length === 0) {
      loadError = "No se encontraron archivos MBTiles. Coloca un archivo .mbtiles en la carpeta data/maps/ del proyecto y reinicia la aplicación.";
      mapError.set(loadError);
      isLoading = false;
      return;
    }

    const firstMap = maps[0];
    selectedMapPath = firstMap.path;
    currentMapPath.set(firstMap.path);

    try {
      const gisConfig = await loadMapInfo(firstMap);

      const mapConfig = buildMapConfig(firstMap);
      mapConfig.center = gisConfig.center;
      mapConfig.zoom = gisConfig.zoom;
      mapConfig.minZoom = gisConfig.min_zoom;
      mapConfig.maxZoom = gisConfig.max_zoom;

      map = createMap(mapConfig);
      mapLoaded.set(true);

      map.on("mousemove", (e) => {
        cursorCoords.set({ lat: e.lngLat.lat, lng: e.lngLat.lng });
        cursorZoom.set(map.getZoom());
        mapZoom.set(map.getZoom());
      });

      map.on("zoomend", () => {
        cursorZoom.set(map.getZoom());
        mapZoom.set(map.getZoom());
      });

      map.on("load", () => {
        isLoading = false;
      });

      map.on("error", (e) => {
        console.error("MapLibre error:", e.error?.message);
      });
    } catch (e) {
      loadError = `Error al cargar el mapa: ${e}`;
      mapError.set(loadError);
      isLoading = false;
    }
  });

  onDestroy(() => {
    destroyMap(map);
  });

  async function selectMap(path: string) {
    const m = maps.find((mm) => mm.path === path);
    if (!m) return;

    selectedMapPath = path;
    currentMapPath.set(path);

    try {
      const gisConfig = await loadMapInfo(m);
      const tileFormat = getTileFormat(m.metadata);

      setTilePath(path, tileFormat);

      const style = $mapStyle === "online"
        ? createOnlineStyle()
        : createOfflineStyle(tileFormat, getVectorLayers(m.metadata));

      map.setStyle(style);
      map.once("style.load", () => {
        applyMapConfig(map, m, gisConfig);
      });
    } catch (e) {
      console.error("Error al cambiar de mapa:", e);
    }
  }
</script>

<div class="relative w-full h-full">
  <div bind:this={mapContainer} class="w-full h-full"></div>

  {#if isLoading}
    <div class="absolute inset-0 z-20 flex items-center justify-center bg-gray-100/80">
      <div class="text-center">
        <div class="w-8 h-8 border-4 border-blue-500 border-t-transparent rounded-full animate-spin mx-auto mb-2"></div>
        <p class="text-sm text-gray-600">Cargando mapa...</p>
      </div>
    </div>
  {/if}

  {#if loadError}
    <div class="absolute inset-0 z-20 flex items-center justify-center bg-gray-100/80">
      <div class="bg-white rounded-xl shadow-lg p-6 max-w-md text-center">
        <div class="text-4xl mb-3">🗺️</div>
        <h2 class="text-lg font-semibold text-gray-800 mb-2">Mapa no disponible</h2>
        <p class="text-sm text-gray-600 mb-4">{loadError}</p>
        {#if maps.length === 0}
          <p class="text-xs text-gray-400">Formatos soportados: .mbtiles</p>
        {/if}
      </div>
    </div>
  {/if}

  <!-- Selector de mapas (si hay más de uno) -->
  {#if maps.length > 1 && !loadError}
    <div class="absolute top-4 left-4 z-10">
      <select
        class="text-sm border border-gray-300 rounded-lg px-3 py-2 bg-white shadow-md focus:outline-none focus:ring-2 focus:ring-blue-500"
        onchange={(e) => selectMap((e.target as HTMLSelectElement).value)}
      >
        {#each maps as m}
          <option value={m.path} selected={m.path === selectedMapPath}>
            {m.name} ({getTileFormat(m.metadata).toUpperCase()})
          </option>
        {/each}
      </select>
    </div>
  {/if}

  <!-- Barra de estado: coordenadas + zoom -->
  {#if !loadError}
    <div class="absolute bottom-2 left-2 z-10 flex gap-3 text-xs text-gray-500 bg-white/80 px-3 py-1.5 rounded shadow-sm">
      <span>
        Lat: {$cursorCoords.lat.toFixed(5)}
      </span>
      <span>
        Lon: {$cursorCoords.lng.toFixed(5)}
      </span>
      <span class="font-medium text-gray-700">
        Zoom: {$cursorZoom.toFixed(1)}
      </span>
    </div>
  {/if}

  <!-- Watermark -->
  <div class="absolute bottom-2 right-2 z-10 text-xs text-gray-400 bg-white/70 px-2 py-1 rounded">
    VladMap_Pro &mdash; Cochabamba
  </div>
</div>
