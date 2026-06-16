<script lang="ts">
  import "../app.css";
  import Notification from "$lib/components/Notification.svelte";
</script>

<div class="flex h-screen w-screen overflow-hidden bg-gray-50">
  <main class="flex-1 relative">
    <slot />
  </main>
</div>

<Notification />
