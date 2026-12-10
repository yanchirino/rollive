<script lang="ts">
  import { refreshLive } from './broadcastStore.svelte';
  import { LIVE_POLL_MS } from './LIVE_POLL_MS';

  $effect(() => {
    const timer = setInterval(() => void refreshLive().catch(() => undefined), LIVE_POLL_MS);
    return () => clearInterval(timer);
  });
</script>
