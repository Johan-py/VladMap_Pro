<script lang="ts">
  import { searchFilter } from "$lib/stores/projects";

  let value = $state("");

  function onInput() {
    searchFilter.set({ query: value || undefined });
  }

  function clear() {
    value = "";
    searchFilter.set({});
  }
</script>

<div class="relative">
  <svg
    class="absolute left-2.5 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-400"
    fill="none" stroke="currentColor" viewBox="0 0 24 24"
  >
    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
      d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"/>
  </svg>
  <input
    type="text"
    placeholder="Buscar proyectos..."
    class="w-full pl-8 pr-8 py-2 text-sm border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent outline-none"
    bind:value={value}
    oninput={onInput}
  />
  {#if value}
    <button
      class="absolute right-2 top-1/2 -translate-y-1/2 text-gray-400 hover:text-gray-600 cursor-pointer"
      onclick={clear}
    >
      <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
      </svg>
    </button>
  {/if}
</div>
