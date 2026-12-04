<script lang="ts">
  import ContextMenu from '$src/shared/ui/ContextMenu.svelte';
  import TransitionsWindow from '$src/features/transition/TransitionsWindow.svelte';
  import { setups } from '$src/features/setups/setupStore.svelte';

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();
</script>

{#if setups.active}<TransitionsWindow setup={setups.active} {onclose} />{/if}
<ContextMenu />
