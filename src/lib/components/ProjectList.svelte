<script lang="ts">
  import { filteredProjects, loadProjectDetails } from "$lib/stores/projects";
  import { selectedMarkerId } from "$lib/stores/map";
  import { showProjectDetail, editingProjectId, showProjectForm } from "$lib/stores/ui";
  import { formatDate } from "$lib/utils/format";
  import type { ProjectSummary } from "$lib/types";

  function selectProject(p: ProjectSummary) {
    selectedMarkerId.set(p.id);
    showProjectDetail.set(true);
    loadProjectDetails(p.id);
  }

  function editProject(e: Event, id: string) {
    e.stopPropagation();
    editingProjectId.set(id);
    showProjectForm.set(true);
  }
</script>

<div class="space-y-1 px-1">
  {#if $filteredProjects.length === 0}
    <div class="text-center py-8 text-gray-400 text-sm">
      <p>No se encontraron proyectos</p>
    </div>
  {:else}
    {#each $filteredProjects as project (project.id)}
      <button
        class="w-full text-left px-3 py-2.5 rounded-lg hover:bg-gray-50 transition-colors cursor-pointer border border-transparent hover:border-gray-200"
        class:bg-blue-50={$selectedMarkerId === project.id}
        onclick={() => selectProject(project)}
      >
        <div class="flex items-start justify-between">
          <div class="min-w-0 flex-1">
            <p class="text-sm font-medium text-gray-900 truncate">
              {project.nombre}
            </p>
            {#if project.cliente}
              <p class="text-xs text-gray-500 truncate">{project.cliente}</p>
            {/if}
            {#if project.direccion}
              <p class="text-xs text-gray-400 truncate mt-0.5">{project.direccion}</p>
            {/if}
          </div>
          <div class="flex items-center gap-1 ml-2">
            {#if project.estado}
              <span
                class="inline-block w-2 h-2 rounded-full"
                class:bg-green-500={project.estado === 'activo'}
                class:bg-blue-500={project.estado === 'finalizado'}
                class:bg-yellow-500={project.estado === 'pausado'}
                class:bg-gray-400={project.estado !== 'activo' && project.estado !== 'finalizado' && project.estado !== 'pausado'}
              ></span>
            {/if}
          </div>
        </div>
        <p class="text-xs text-gray-400 mt-1">{formatDate(project.fecha_actualizacion)}</p>
      </button>
    {/each}
  {/if}
</div>
