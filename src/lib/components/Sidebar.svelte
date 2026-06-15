<script lang="ts">
  import SearchBar from "./SearchBar.svelte";
  import ProjectList from "./ProjectList.svelte";
  import { sidebarOpen, showProjectForm } from "$lib/stores/ui";
  import { mapStyle } from "$lib/stores/map";
  import type { MapMode } from "$lib/map/maplibre";
</script>

<aside class="flex flex-col h-full">
  <header class="flex items-center justify-between px-4 py-3 border-b border-gray-200">
    <h1 class="text-lg font-bold text-gray-800 tracking-tight">VladMap_Pro</h1>
    <div class="flex gap-1">
      <button
        class="p-1.5 rounded-md hover:bg-gray-100 text-gray-500 cursor-pointer"
        onclick={() => (sidebarOpen.set(false))}
        title="Cerrar panel"
      >
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 19l-7-7 7-7m8 14l-7-7 7-7"/>
        </svg>
      </button>
    </div>
  </header>

  <div class="px-3 py-2">
    <SearchBar />
  </div>

  <div class="flex-1 overflow-y-auto">
    <ProjectList />
  </div>

  <footer class="border-t border-gray-200 p-3 space-y-2">
    <select
      class="w-full text-sm border border-gray-300 rounded-md px-2 py-1.5 bg-white"
      bind:value={$mapStyle}
    >
      <option value="offline">Mapa Offline</option>
      <option value="online">Mapa Online</option>
    </select>

    <button
      class="w-full flex items-center justify-center gap-2 px-3 py-2 bg-blue-600 text-white text-sm font-medium rounded-md hover:bg-blue-700 transition-colors cursor-pointer"
      onclick={() => (showProjectForm.set(true))}
    >
      <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4"/>
      </svg>
      Nuevo Proyecto
    </button>
  </footer>
</aside>
