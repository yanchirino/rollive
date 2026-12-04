<script lang="ts">
  import { UserRound } from '@lucide/svelte';
  import Icon from '$ui/Icon.svelte';
  import Video from '$src/shared/ui/Video.svelte';
  import { devices, hasCamera } from './devices.svelte';

  interface Props {
    name: string;
  }

  let { name }: Props = $props();
</script>

<div class="preview">
  {#if devices.camOn && hasCamera()}
    <Video stream={devices.local} label={name} muted mirror />
  {:else}
    <div class="silhouette"><Icon icon={UserRound} size={96} /></div>
  {/if}
  {#if name}<span class="name">{name}</span>{/if}
</div>

<style>
  .preview {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    border-radius: inherit;
    background: var(--color-bg-overlay);
  }

  .silhouette {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: var(--color-text-secondary);
  }

  .silhouette :global(svg) {
    width: min(40%, 96px);
    height: auto;
  }

  .name {
    position: absolute;
    left: var(--space-md);
    bottom: var(--space-md);
    font: var(--text-label);
    text-shadow: 0 1px 2px var(--color-bg-canvas);
  }
</style>
