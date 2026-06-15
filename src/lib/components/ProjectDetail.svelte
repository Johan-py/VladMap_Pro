<script lang="ts">
  import { currentProject, removeProject } from "$lib/stores/projects";
  import { showProjectDetail, editingProjectId, showProjectForm, notify } from "$lib/stores/ui";
  import { formatDate, tagsToArray } from "$lib/utils/format";
  import { openFileWithApp } from "$lib/api/projects";

  const project = $derived($currentProject);

  function edit() {
    if (project) {
      editingProjectId.set(project.id);
      showProjectForm.set(true);
    }
  }

  async function handleDelete() {
    if (!project) return;
    if (!confirm(`¿Eliminar "${project.nombre}"? Esta acción no se puede deshacer.`)) return;
    try {
      await removeProject(project.id);
      showProjectDetail.set(false);
      notify("success", "Proyecto eliminado");
    } catch (e) {
      notify("error", typeof e === "string" ? e : "Error al eliminar");
    }
  }

  async function openFile() {
    if (project?.ruta_archivo) {
      try {
        await openFileWithApp(project.ruta_archivo);
      } catch (e) {
        notify("error", typeof e === "string" ? e : "No se pudo abrir el archivo");
      }
    }
  }

  function close() {
    showProjectDetail.set(false);
  }
</script>

{#if project}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="fixed inset-0 z-40 flex items-start justify-center pt-16"
    onclick={close}
    onkeydown={(e) => e.key === "Escape" && close()}
  >
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="bg-white rounded-xl shadow-2xl w-full max-w-lg mx-4 overflow-hidden"
      onclick={(e) => e.stopPropagation()}
      onkeydown={() => {}}
    >
      <div class="px-6 py-4 border-b border-gray-200 flex items-start justify-between">
        <div>
          <h2 class="text-xl font-semibold text-gray-900">{project.nombre}</h2>
          {#if project.cliente}
            <p class="text-sm text-gray-500 mt-0.5">Cliente: {project.cliente}</p>
          {/if}
        </div>
        <button class="text-gray-400 hover:text-gray-600 cursor-pointer" onclick={close}>
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
          </svg>
        </button>
      </div>

      <div class="p-6 space-y-4 text-sm">
        {#if project.descripcion}
          <div>
            <h3 class="font-medium text-gray-700 mb-1">Descripción</h3>
            <p class="text-gray-600">{project.descripcion}</p>
          </div>
        {/if}

        {#if project.direccion}
          <div>
            <h3 class="font-medium text-gray-700 mb-1">Dirección</h3>
            <p class="text-gray-600">{project.direccion}</p>
          </div>
        {/if}

        {#if project.latitud && project.longitud}
          <div class="grid grid-cols-2 gap-4">
            <div>
              <h3 class="font-medium text-gray-700 mb-1">Latitud</h3>
              <p class="text-gray-600">{project.latitud.toFixed(6)}</p>
            </div>
            <div>
              <h3 class="font-medium text-gray-700 mb-1">Longitud</h3>
              <p class="text-gray-600">{project.longitud.toFixed(6)}</p>
            </div>
          </div>
        {/if}

        <div class="grid grid-cols-2 gap-4">
          {#if project.colindante_norte}
            <div>
              <h3 class="font-medium text-gray-700 mb-1">Norte</h3>
              <p class="text-gray-600">{project.colindante_norte}</p>
            </div>
          {/if}
          {#if project.colindante_sur}
            <div>
              <h3 class="font-medium text-gray-700 mb-1">Sur</h3>
              <p class="text-gray-600">{project.colindante_sur}</p>
            </div>
          {/if}
          {#if project.colindante_este}
            <div>
              <h3 class="font-medium text-gray-700 mb-1">Este</h3>
              <p class="text-gray-600">{project.colindante_este}</p>
            </div>
          {/if}
          {#if project.colindante_oeste}
            <div>
              <h3 class="font-medium text-gray-700 mb-1">Oeste</h3>
              <p class="text-gray-600">{project.colindante_oeste}</p>
            </div>
          {/if}
        </div>

        {#if project.ruta_archivo}
          <div>
            <h3 class="font-medium text-gray-700 mb-1">Archivo asociado</h3>
            <button
              onclick={openFile}
              class="flex items-center gap-2 text-blue-600 hover:text-blue-800 cursor-pointer"
            >
              <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"/>
              </svg>
              <span class="truncate">{project.ruta_archivo.split("/").pop()}</span>
            </button>
          </div>
        {/if}

        {#if project.etiquetas}
          <div>
            <h3 class="font-medium text-gray-700 mb-1">Etiquetas</h3>
            <div class="flex flex-wrap gap-1.5">
              {#each tagsToArray(project.etiquetas) as tag}
                <span class="px-2 py-0.5 bg-gray-100 text-gray-600 text-xs rounded-full">{tag}</span>
              {/each}
            </div>
          </div>
        {/if}

        <div class="text-xs text-gray-400 space-y-1 pt-2 border-t border-gray-100">
          <p>Estado: <span class="font-medium">{project.estado ?? "activo"}</span></p>
          <p>Creado: {formatDate(project.fecha_creacion)}</p>
          <p>Actualizado: {formatDate(project.fecha_actualizacion)}</p>
        </div>
      </div>

      <div class="px-6 py-3 bg-gray-50 border-t border-gray-200 flex justify-end gap-2">
        <button
          onclick={handleDelete}
          class="px-3 py-1.5 text-sm text-red-600 hover:bg-red-50 rounded-lg cursor-pointer"
        >
          Eliminar
        </button>
        <button
          onclick={edit}
          class="px-3 py-1.5 text-sm bg-blue-600 text-white rounded-lg hover:bg-blue-700 cursor-pointer"
        >
          Editar
        </button>
      </div>
    </div>
  </div>
{/if}
