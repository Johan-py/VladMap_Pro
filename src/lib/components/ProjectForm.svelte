<script lang="ts">
  import { createNewProject, updateExistingProject } from "$lib/stores/projects";
  import { showProjectForm, editingProjectId, notify, sidebarOpen } from "$lib/stores/ui";
  import { currentProject } from "$lib/stores/projects";
  import type { CreateProject, UpdateProject } from "$lib/types";
  import { onMount } from "svelte";

  let nombre = $state("");
  let descripcion = $state("");
  let cliente = $state("");
  let direccion = $state("");
  let latitud = $state("");
  let longitud = $state("");
  let colindante_norte = $state("");
  let colindante_sur = $state("");
  let colindante_este = $state("");
  let colindante_oeste = $state("");
  let etiquetas = $state("");
  let estado = $state("activo");
  let ruta_archivo = $state("");
  let saving = $state(false);
  let error = $state("");

  const isEditing = $derived($editingProjectId !== null);

  onMount(() => {
    if (isEditing && $currentProject) {
      const p = $currentProject;
      nombre = p.nombre;
      descripcion = p.descripcion ?? "";
      cliente = p.cliente ?? "";
      direccion = p.direccion ?? "";
      latitud = p.latitud?.toString() ?? "";
      longitud = p.longitud?.toString() ?? "";
      colindante_norte = p.colindante_norte ?? "";
      colindante_sur = p.colindante_sur ?? "";
      colindante_este = p.colindante_este ?? "";
      colindante_oeste = p.colindante_oeste ?? "";
      etiquetas = p.etiquetas ?? "";
      estado = p.estado ?? "activo";
      ruta_archivo = p.ruta_archivo ?? "";
    }
  });

  function close() {
    showProjectForm.set(false);
    editingProjectId.set(null);
  }

  function parseCoord(val: string): number | null {
    const n = parseFloat(val);
    return isNaN(n) ? null : n;
  }

  async function handleSubmit() {
    if (!nombre.trim()) {
      error = "El nombre es obligatorio";
      return;
    }
    saving = true;
    error = "";
    try {
      if (isEditing && $editingProjectId) {
        const input: UpdateProject = {
          id: $editingProjectId,
          nombre: nombre.trim() || undefined,
          descripcion: descripcion.trim() || null,
          cliente: cliente.trim() || null,
          direccion: direccion.trim() || null,
          latitud: parseCoord(latitud),
          longitud: parseCoord(longitud),
          colindante_norte: colindante_norte.trim() || null,
          colindante_sur: colindante_sur.trim() || null,
          colindante_este: colindante_este.trim() || null,
          colindante_oeste: colindante_oeste.trim() || null,
          etiquetas: etiquetas.trim() || null,
          estado: estado || null,
          ruta_archivo: ruta_archivo.trim() || null,
        };
        await updateExistingProject(input);
        notify("success", "Proyecto actualizado");
      } else {
        const input: CreateProject = {
          nombre: nombre.trim(),
          descripcion: descripcion.trim() || null,
          cliente: cliente.trim() || null,
          direccion: direccion.trim() || null,
          latitud: parseCoord(latitud),
          longitud: parseCoord(longitud),
          colindante_norte: colindante_norte.trim() || null,
          colindante_sur: colindante_sur.trim() || null,
          colindante_este: colindante_este.trim() || null,
          colindante_oeste: colindante_oeste.trim() || null,
          etiquetas: etiquetas.trim() || null,
          estado: estado || null,
          ruta_archivo: ruta_archivo.trim() || null,
        };
        await createNewProject(input);
        notify("success", "Proyecto creado");
      }
      close();
    } catch (e) {
      error = typeof e === "string" ? e : "Error al guardar el proyecto";
    } finally {
      saving = false;
    }
  }

  async function selectFile() {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({
        multiple: false,
        filters: [
          { name: "Archivos Vectorworks", extensions: ["vwx", "vwx~", "mcd"] },
          { name: "Todos los archivos", extensions: ["*"] },
        ],
      });
      if (selected) ruta_archivo = selected;
    } catch {
      // file dialog not available in browser dev
      ruta_archivo = "/ruta/ejemplo.vwx";
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="fixed inset-0 z-50 flex items-center justify-center bg-black/40"
  onclick={close}
  onkeydown={(e) => e.key === "Escape" && close()}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="bg-white rounded-xl shadow-2xl w-full max-w-2xl max-h-[90vh] overflow-y-auto"
    onclick={(e) => e.stopPropagation()}
    onkeydown={() => {}}
  >
    <div class="flex items-center justify-between px-6 py-4 border-b border-gray-200">
      <h2 class="text-lg font-semibold text-gray-800">
        {isEditing ? "Editar Proyecto" : "Nuevo Proyecto"}
      </h2>
      <button class="text-gray-400 hover:text-gray-600 cursor-pointer" onclick={close}>
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
        </svg>
      </button>
    </div>

    <form class="p-6 space-y-4" onsubmit={(e) => { e.preventDefault(); handleSubmit(); }}>
      {#if error}
        <div class="p-3 bg-red-50 text-red-700 text-sm rounded-lg">{error}</div>
      {/if}

      <div class="grid grid-cols-2 gap-4">
        <div class="col-span-2">
          <label class="block text-sm font-medium text-gray-700 mb-1">Nombre *</label>
          <input type="text" bind:value={nombre} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" />
        </div>

        <div class="col-span-2">
          <label class="block text-sm font-medium text-gray-700 mb-1">Descripción</label>
          <textarea bind:value={descripcion} rows={3} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none"></textarea>
        </div>

        <div>
          <label class="block text-sm font-medium text-gray-700 mb-1">Cliente</label>
          <input type="text" bind:value={cliente} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" />
        </div>

        <div>
          <label class="block text-sm font-medium text-gray-700 mb-1">Estado</label>
          <select bind:value={estado} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none bg-white">
            <option value="activo">Activo</option>
            <option value="finalizado">Finalizado</option>
            <option value="pausado">Pausado</option>
          </select>
        </div>

        <div class="col-span-2">
          <label class="block text-sm font-medium text-gray-700 mb-1">Dirección</label>
          <input type="text" bind:value={direccion} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" />
        </div>

        <div>
          <label class="block text-sm font-medium text-gray-700 mb-1">Latitud</label>
          <input type="number" step="any" bind:value={latitud} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" placeholder="-17.3895" />
        </div>

        <div>
          <label class="block text-sm font-medium text-gray-700 mb-1">Longitud</label>
          <input type="number" step="any" bind:value={longitud} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" placeholder="-66.1568" />
        </div>

        <div>
          <label class="block text-sm font-medium text-gray-700 mb-1">Colindante Norte</label>
          <input type="text" bind:value={colindante_norte} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" />
        </div>

        <div>
          <label class="block text-sm font-medium text-gray-700 mb-1">Colindante Sur</label>
          <input type="text" bind:value={colindante_sur} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" />
        </div>

        <div>
          <label class="block text-sm font-medium text-gray-700 mb-1">Colindante Este</label>
          <input type="text" bind:value={colindante_este} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" />
        </div>

        <div>
          <label class="block text-sm font-medium text-gray-700 mb-1">Colindante Oeste</label>
          <input type="text" bind:value={colindante_oeste} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" />
        </div>

        <div class="col-span-2">
          <label class="block text-sm font-medium text-gray-700 mb-1">Archivo asociado</label>
          <div class="flex gap-2">
            <input type="text" bind:value={ruta_archivo} class="flex-1 border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" placeholder="Ruta del archivo .vwx" />
            <button type="button" onclick={selectFile} class="px-3 py-2 text-sm border border-gray-300 rounded-lg hover:bg-gray-50 cursor-pointer">
              Examinar
            </button>
          </div>
        </div>

        <div class="col-span-2">
          <label class="block text-sm font-medium text-gray-700 mb-1">Etiquetas (separadas por coma)</label>
          <input type="text" bind:value={etiquetas} class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 outline-none" placeholder="vivienda, comercial, patrimonial" />
        </div>
      </div>

      <div class="flex justify-end gap-3 pt-4 border-t border-gray-100">
        <button type="button" onclick={close} class="px-4 py-2 text-sm text-gray-700 hover:bg-gray-100 rounded-lg cursor-pointer">
          Cancelar
        </button>
        <button type="submit" disabled={saving} class="px-4 py-2 text-sm bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 cursor-pointer">
          {saving ? "Guardando..." : isEditing ? "Actualizar" : "Crear Proyecto"}
        </button>
      </div>
    </form>
  </div>
</div>
