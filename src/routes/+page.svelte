<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import type maplibregl from "maplibre-gl";
  import { createMap, destroyMap, setTilePath, createOfflineStyle, createOnlineStyle, type MapConfig, type TileFormat } from "$lib/map/maplibre";
  import { createGoogleMap, destroyGoogleMap } from "$lib/map/google-maps";
  import { invoke } from "@tauri-apps/api/core";
  import { cursorCoords, cursorZoom, mapLoaded, mapZoom, mapSource, currentMapPath, currentMapConfig, mapError } from "$lib/stores/map";
  import type { MapInfo, MapSource } from "$lib/types";

  let mapContainer: HTMLDivElement;
  let googleContainer: HTMLDivElement;
  let map: maplibregl.Map | null = null;
  let maps: MapInfo[] = [];
  let selectedMapPath: string | null = null;
  let isLoading = true;
  let loadError: string | null = null;

  const DEFAULT_CENTER: [number, number] = [-66.1568, -17.3895];
  const DEFAULT_ZOOM = 13;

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

  function applyMapConfig(mp: maplibregl.Map, m: MapInfo, config: { center: [number, number]; zoom: number; min_zoom: number; max_zoom: number }) {
    const tileFormat = getTileFormat(m.metadata);
    setTilePath(m.path, tileFormat);
    mp.setMinZoom(config.min_zoom);
    mp.setMaxZoom(config.max_zoom);
    mp.setCenter(config.center);
    mp.setZoom(config.zoom);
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

  function setupMapEvents(mp: maplibregl.Map) {
    mp.on("mousemove", (e) => {
      cursorCoords.set({ lat: e.lngLat.lat, lng: e.lngLat.lng });
      cursorZoom.set(mp.getZoom());
      mapZoom.set(mp.getZoom());
    });

    mp.on("zoomend", () => {
      cursorZoom.set(mp.getZoom());
      mapZoom.set(mp.getZoom());
    });

    mp.on("load", () => {
      isLoading = false;
    });

    mp.on("error", (e) => {
      console.error("MapLibre error:", e.error?.message);
    });
  }

  async function initOfflineMap(m: MapInfo) {
    try {
      const gisConfig = await loadMapInfo(m);
      const mc = buildMapConfig(m);
      mc.center = gisConfig.center;
      mc.zoom = gisConfig.zoom;
      mc.minZoom = gisConfig.min_zoom;
      mc.maxZoom = gisConfig.max_zoom;
      map = createMap(mc);
      mapLoaded.set(true);
      setupMapEvents(map);
    } catch (e) {
      loadError = `Error al cargar el mapa: ${e}`;      mapError.set(loadError);
      isLoading = false;
      return;   // evitar seguir usando `map` si es null
    }

  }

  function initOsmMap() {
    map = createMap({
      container: mapContainer,
      mode: "online",
      center: DEFAULT_CENTER,
      zoom: DEFAULT_ZOOM,
      minZoom: 2,
      maxZoom: 19,
    });
    mapLoaded.set(true);
    setupMapEvents(map);
  }

  async function initGoogleMap() {
    try {
      const gMap = await createGoogleMap(googleContainer, DEFAULT_CENTER, DEFAULT_ZOOM);

      gMap.addListener("mousemove", (e: google.maps.MapMouseEvent) => {
        if (e.latLng) {
          cursorCoords.set({ lat: e.latLng.lat(), lng: e.latLng.lng() });
          cursorZoom.set(gMap.getZoom() ?? 0);
          mapZoom.set(gMap.getZoom() ?? 0);
        }
      });

      gMap.addListener("zoom_changed", () => {
        cursorZoom.set(gMap.getZoom() ?? 0);
        mapZoom.set(gMap.getZoom() ?? 0);
      });

      mapLoaded.set(true);
    } catch (e) {
      loadError = `Error al cargar Google Maps: ${e}`;
      mapError.set(loadError);
    }
    isLoading = false;
  }

  function destroyCurrentMap() {
    if (map) {
      destroyMap(map);
      map = null;
    }
    destroyGoogleMap();
  }

  async function switchSource(source: MapSource) {
    if (source === $mapSource) return;
    if (source === "offline" && maps.length === 0) return;

    isLoading = true;
    loadError = null;
    mapError.set(null);
    mapLoaded.set(false);

    destroyCurrentMap();
    mapSource.set(source); 

    switch (source) {
      case "offline": {
        const targetMap = maps[0];
        selectedMapPath = targetMap.path;
        currentMapPath.set(targetMap.path);
        await initOfflineMap(targetMap);
        break;
      }
      case "osm":
        currentMapPath.set(null);
        initOsmMap();
        break;
      case "google":
        currentMapPath.set(null);
        await initGoogleMap();
        break;
    }
  }

  onMount(async () => {
    try {
      maps = await invoke<MapInfo[]>("get_available_maps");
    } catch (e) {
      loadError = `Error al buscar mapas: ${e}`;
      mapError.set(loadError);
      isLoading = false;
      return;
    }

    if (maps.length > 0) {
      selectedMapPath = maps[0].path;
      currentMapPath.set(maps[0].path);
      await initOfflineMap(maps[0]);
    } else {
      initOsmMap();
    }
  });

  onDestroy(() => {
    destroyCurrentMap();
  });

  async function selectMap(path: string) {
    if ($mapSource !== "offline") return;
    const m = maps.find((mm) => mm.path === path);
    if (!m) return;

    selectedMapPath = path;
    currentMapPath.set(path);

    try {
      const gisConfig = await loadMapInfo(m);
      const tileFormat = getTileFormat(m.metadata);

      setTilePath(path, tileFormat);

      if (map) {
        map.setStyle(createOfflineStyle(tileFormat, getVectorLayers(m.metadata)));
        map.once("style.load", () => {
          if (map) applyMapConfig(map, m, gisConfig);
        });
      }
    } catch (e) {
      console.error("Error al cambiar de mapa:", e);
    }
  }

  function sourceLabel(source: MapSource): string {
    switch (source) {
      case "offline": return "Local";
      case "osm": return "OSM";
      case "google": return "Google Maps";
    }
  }

  function sourceDisabled(source: MapSource): boolean {
    return source === "offline" && maps.length === 0;
  }
</script>

<div class="relative w-full h-full">
  <div bind:this={mapContainer} class="w-full h-full" class:hidden={$mapSource === "google"}></div>
  <div bind:this={googleContainer} class="w-full h-full" class:hidden={$mapSource !== "google"}></div>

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

  <!-- Selector de fuente del mapa -->
  <div class="absolute top-4 left-1/2 -translate-x-1/2 z-10 flex gap-1 bg-white/90 rounded-lg shadow-md p-1">
    {#each ["offline", "osm", "google"] as source}
      {@const src = source as MapSource}
      <button
        class="px-3 py-1.5 text-xs font-medium rounded-md transition-colors {src === $mapSource ? 'bg-blue-600 text-white' : 'text-gray-600 hover:bg-gray-200'} {sourceDisabled(src) ? 'opacity-40 cursor-not-allowed' : 'cursor-pointer'}"
        onclick={() => switchSource(src)}
        disabled={sourceDisabled(src)}
      >
        {sourceLabel(src)}
      </button>
    {/each}
  </div>

  <!-- Selector de mapas locales (solo en modo offline) -->
  {#if $mapSource === "offline" && maps.length > 1 && !loadError}
    <div class="absolute top-16 left-4 z-10">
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
