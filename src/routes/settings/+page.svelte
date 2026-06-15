<script lang="ts">
  import { mapStyle } from "$lib/stores/map";
  import { sidebarOpen } from "$lib/stores/ui";
  import { onMount } from "svelte";
  import { getDbStats } from "$lib/api/projects";
  import type { DbStats } from "$lib/types";

  let stats = $state<DbStats | null>(null);

  onMount(async () => {
    try {
      const raw = await getDbStats();
      stats = JSON.parse(raw);
    } catch {}
  });
</script>

<div class="p-6 max-w-2xl mx-auto">
  <h1 class="text-2xl font-bold text-gray-800 mb-6">Configuración</h1>

  <div class="space-y-6">
    <section class="bg-white rounded-lg border border-gray-200 p-4">
      <h2 class="text-lg font-semibold text-gray-700 mb-3">Mapa</h2>
      <label class="block text-sm font-medium text-gray-600 mb-1">Fuente del mapa</label>
      <select
        class="w-full max-w-xs border border-gray-300 rounded-lg px-3 py-2 text-sm bg-white"
        bind:value={$mapStyle}
      >
        <option value="offline">Offline (MBTiles)</option>
        <option value="online">Online (OpenStreetMap)</option>
      </select>
      <p class="text-xs text-gray-400 mt-1">Modo offline requiere tiles MBTiles en data/maps/</p>
    </section>

    <section class="bg-white rounded-lg border border-gray-200 p-4">
      <h2 class="text-lg font-semibold text-gray-700 mb-3">Interfaz</h2>
      <label class="flex items-center gap-2 cursor-pointer">
        <input type="checkbox" bind:checked={$sidebarOpen} class="rounded" />
        <span class="text-sm text-gray-600">Mostrar panel lateral</span>
      </label>
    </section>

    <section class="bg-white rounded-lg border border-gray-200 p-4">
      <h2 class="text-lg font-semibold text-gray-700 mb-3">Base de datos</h2>
      {#if stats}
        <div class="text-sm text-gray-600 space-y-1">
          <p>Proyectos almacenados: <strong>{stats.project_count}</strong></p>
          <p>Tamaño de BD: <strong>{stats.db_size_kb.toFixed(1)} KB</strong></p>
        </div>
      {:else}
        <p class="text-sm text-gray-400">Cargando estadísticas...</p>
      {/if}
    </section>
  </div>
</div>
