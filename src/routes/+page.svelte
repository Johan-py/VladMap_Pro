<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import type maplibregl from "maplibre-gl";
  import { createMap, addProjectMarkers, removeProjectMarkers, addMeasurementLayer, removeMeasurementLayer, type MapConfig } from "$lib/map/maplibre";
  import { mapStyle, mapCenter, mapZoom, selectedMarkerId, measurementMode, measurementPoints, measurementDistance } from "$lib/stores/map";
  import { sidebarOpen } from "$lib/stores/ui";
  import { projects, loadProjectDetails } from "$lib/stores/projects";
  import { showProjectDetail } from "$lib/stores/ui";
  import { getMapMarkers } from "$lib/api/projects";
  import { formatDistance } from "$lib/utils/format";
  import ProjectForm from "$lib/components/ProjectForm.svelte";
  import ProjectDetail from "$lib/components/ProjectDetail.svelte";
  import { showProjectForm, editingProjectId } from "$lib/stores/ui";
  import { currentProject } from "$lib/stores/projects";

  let mapContainer: HTMLDivElement;
  let map: maplibregl.Map;
  let markers: Array<{ id: string; nombre: string; latitud: number; longitud: number; estado: string | null }> = [];

  const MEASUREMENT_SOURCE = "measurement";

  onMount(async () => {
    const config: MapConfig = {
      container: mapContainer,
      center: [-66.1568, -17.3895],
      zoom: 13,
      mode: "offline",
    };
    map = createMap(config);

    map.on("load", async () => {
      await refreshMarkers();
    });

    // Click on map to place measurement points
    map.on("click", (e) => {
      if ($measurementMode) {
        const { lng, lat } = e.lngLat;
        measurementPoints.update((pts) => [...pts, { lat, lng }]);

        const pts = $measurementPoints;
        if (pts.length >= 2) {
          let total = 0;
          for (let i = 1; i < pts.length; i++) {
            total += haversine(pts[i - 1], pts[i]);
          }
          measurementDistance.set(total);
        }
      }
    });
  });

  $effect(() => {
    const pts = $measurementPoints;
    if (map?.isStyleLoaded()) {
      if (pts.length > 0) {
        addMeasurementLayer(map, pts);
      } else {
        removeMeasurementLayer(map);
      }
    }
  });

  $effect(() => {
    const style = $mapStyle;
    if (map?.isStyleLoaded()) {
      map.setStyle(
        style === "online"
          ? {
              version: 8,
              sources: {
                osm: {
                  type: "raster",
                  tiles: [
                    "https://tile.openstreetmap.org/{z}/{x}/{y}.png",
                  ],
                  tileSize: 256,
                  attribution: "&copy; OpenStreetMap contributors",
                },
              },
              layers: [{ id: "osm", type: "raster", source: "osm" }],
            }
          : {
              version: 8,
              sources: {},
              layers: [],
            }
      );
      map.once("style.load", () => {
        refreshMarkers();
      });
    }
  });

  $effect(() => {
    const id = $selectedMarkerId;
    if (id && map) {
      const p = markers.find((m) => m.id === id);
      if (p) {
        map.flyTo({ center: [p.longitud, p.latitud], zoom: 16 });
      }
    }
  });

  onDestroy(() => {
    map?.remove();
  });

  async function refreshMarkers() {
    try {
      const data = await getMapMarkers();
      markers = data.filter((m) => m.latitud !== null && m.longitud !== null) as typeof markers;
      if (map && map.isStyleLoaded()) {
        removeProjectMarkers(map);
        addProjectMarkers(map, markers, onMarkerClick);
      }
    } catch {}
  }

  function onMarkerClick(id: string) {
    selectedMarkerId.set(id);
    showProjectDetail.set(true);
    loadProjectDetails(id);
  }

  function toggleMeasurement() {
    measurementMode.update((m) => !m);
    if ($measurementMode) {
      measurementPoints.set([]);
      measurementDistance.set(null);
    } else {
      measurementPoints.set([]);
      measurementDistance.set(null);
      removeMeasurementLayer(map);
    }
  }

  function clearMeasurement() {
    measurementPoints.set([]);
    measurementDistance.set(null);
    removeMeasurementLayer(map);
  }

  function haversine(
    a: { lat: number; lng: number },
    b: { lat: number; lng: number }
  ): number {
    const R = 6371000;
    const dLat = ((b.lat - a.lat) * Math.PI) / 180;
    const dLon = ((b.lng - a.lng) * Math.PI) / 180;
    const sinDLat = Math.sin(dLat / 2);
    const sinDLon = Math.sin(dLon / 2);
    const aVal =
      sinDLat * sinDLat +
      Math.cos((a.lat * Math.PI) / 180) *
        Math.cos((b.lat * Math.PI) / 180) *
        sinDLon * sinDLon;
    return R * 2 * Math.atan2(Math.sqrt(aVal), Math.sqrt(1 - aVal));
  }
</script>

<div class="relative w-full h-full">
  <div bind:this={mapContainer} class="w-full h-full"></div>

  <!-- Toolbar -->
  <div class="absolute top-4 left-4 z-10 flex gap-2">
    <button
      class="p-2 bg-white rounded-lg shadow-md hover:bg-gray-50 transition-colors cursor-pointer"
      class:text-blue-600={$sidebarOpen}
      onclick={() => sidebarOpen.update((v) => !v)}
      title="Panel lateral"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16"/>
      </svg>
    </button>
  </div>

  <!-- Measurement controls -->
  <div class="absolute top-4 right-4 z-10 flex flex-col gap-2">
    <button
      class="p-2 bg-white rounded-lg shadow-md hover:bg-gray-50 transition-colors cursor-pointer"
      class:text-red-600={$measurementMode}
      onclick={toggleMeasurement}
      title="Medir distancia"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 21a4 4 0 01-4-4V5a2 2 0 012-2h4a2 2 0 012 2v12a4 4 0 01-4 4zm0 0h12a2 2 0 002-2v-4a2 2 0 00-2-2h-2.343M11 7.343l1.657-1.657a2 2 0 012.828 0l2.829 2.829a2 2 0 010 2.828l-8.486 8.485M7 17h.01"/>
      </svg>
    </button>
  </div>

  <!-- Measurement info -->
  {#if $measurementMode}
    <div class="absolute bottom-6 left-1/2 -translate-x-1/2 z-10 bg-white rounded-lg shadow-lg px-4 py-3 text-sm">
      {#if $measurementDistance !== null}
        <p class="font-medium text-gray-800">
          Distancia total: {formatDistance($measurementDistance)}
        </p>
      {:else if $measurementPoints.length > 0}
        <p class="text-gray-600">
          {#if $measurementPoints.length === 1}
            Haz clic en otro punto para medir
          {:else}
            Seleccionando puntos...
          {/if}
        </p>
      {:else}
        <p class="text-gray-600">Haz clic en el mapa para medir distancias</p>
      {/if}
      <button
        onclick={clearMeasurement}
        class="mt-1 text-xs text-red-600 hover:text-red-800 cursor-pointer"
      >
        Limpiar
      </button>
    </div>
  {/if}

  <!-- Watermark / attribution -->
  <div class="absolute bottom-2 right-2 z-10 text-xs text-gray-400 bg-white/70 px-2 py-1 rounded">
    VladMap_Pro &mdash; Cochabamba
  </div>
</div>

{#if $showProjectForm}
  <ProjectForm />
{/if}

{#if $showProjectDetail && $currentProject}
  <ProjectDetail />
{/if}
