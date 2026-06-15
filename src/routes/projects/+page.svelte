<script lang="ts">
  import { onMount } from "svelte";
  import { projects, loadProjects } from "$lib/stores/projects";
  import { loadProjectDetails } from "$lib/stores/projects";
  import { showProjectDetail } from "$lib/stores/ui";
  import { selectedMarkerId } from "$lib/stores/map";
  import { formatDate } from "$lib/utils/format";
  import type { ProjectSummary } from "$lib/types";

  onMount(() => {
    loadProjects();
  });

  function viewProject(p: ProjectSummary) {
    selectedMarkerId.set(p.id);
    showProjectDetail.set(true);
    loadProjectDetails(p.id);
  }
</script>

<div class="p-6 max-w-4xl mx-auto">
  <h1 class="text-2xl font-bold text-gray-800 mb-6">Proyectos</h1>

  <div class="grid gap-4">
    {#each $projects as project (project.id)}
      <button
        onclick={() => viewProject(project)}
        class="w-full text-left bg-white rounded-lg border border-gray-200 p-4 hover:shadow-md transition-shadow cursor-pointer"
      >
        <div class="flex items-start justify-between">
          <div>
            <h2 class="text-lg font-semibold text-gray-900">{project.nombre}</h2>
            {#if project.cliente}
              <p class="text-sm text-gray-500">{project.cliente}</p>
            {/if}
            {#if project.direccion}
              <p class="text-sm text-gray-400">{project.direccion}</p>
            {/if}
          </div>
          <span class="text-xs text-gray-400">{formatDate(project.fecha_actualizacion)}</span>
        </div>
        {#if project.latitud && project.longitud}
          <p class="text-xs text-gray-400 mt-2">
            {project.latitud.toFixed(4)}, {project.longitud.toFixed(4)}
          </p>
        {/if}
      </button>
    {:else}
      <div class="text-center py-12 text-gray-400">
        <p>No hay proyectos todavía</p>
      </div>
    {/each}
  </div>
</div>
