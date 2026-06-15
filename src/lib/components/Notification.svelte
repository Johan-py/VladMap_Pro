<script lang="ts">
  import { notification } from "$lib/stores/ui";
</script>

{#if $notification}
  <div
    class="fixed bottom-6 right-6 z-[100] px-4 py-3 rounded-lg shadow-lg text-white text-sm transition-all"
    class:bg-green-600={$notification.type === 'success'}
    class:bg-red-600={$notification.type === 'error'}
    class:bg-blue-600={$notification.type === 'info'}
  >
    {$notification.message}
  </div>
{/if}
