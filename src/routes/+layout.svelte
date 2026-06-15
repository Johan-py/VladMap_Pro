<script lang="ts">
  import "../app.css";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import Notification from "$lib/components/Notification.svelte";
  import { sidebarOpen } from "$lib/stores/ui";
  import { onMount } from "svelte";
  import { loadProjects } from "$lib/stores/projects";

  onMount(() => {
    loadProjects();
  });
</script>

<div class="flex h-screen w-screen overflow-hidden bg-gray-50">
  {#if $sidebarOpen}
    <div class="w-80 min-w-80 border-r border-gray-200 bg-white shadow-sm">
      <Sidebar />
    </div>
  {/if}

  <main class="flex-1 relative">
    <slot />
  </main>
</div>

<Notification />
