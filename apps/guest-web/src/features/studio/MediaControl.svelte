<script lang="ts">
  import type { Snippet } from 'svelte';
  import { ChevronUp } from '@lucide/svelte';
  import { clickOutside } from '$ui/clickOutside';
  import Icon from '$ui/Icon.svelte';
  import DeviceMenu from '../devices/DeviceMenu.svelte';
  import type { DeviceKind } from '../devices/DeviceKind';

  interface Props {
    menuLabel: string;
    kinds: DeviceKind[];
    off: boolean;
    testAudio?: boolean;
    children: Snippet;
  }

  let { menuLabel, kinds, off, testAudio = false, children }: Props = $props();
  let open = $state(false);
</script>

<div class="control" class:off use:clickOutside={() => (open = false)}>
  <button
    class="caret"
    aria-label={menuLabel}
    title={menuLabel}
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <Icon icon={ChevronUp} />
  </button>
  {@render children()}
  {#if open}
    <DeviceMenu label={menuLabel} {kinds} {testAudio} />
  {/if}
</div>

<style>
  .control {
    position: relative;
    display: flex;
    align-items: center;
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
  }

  .control.off {
    background: var(--color-live-default);
    color: var(--color-text-on-danger);
  }

  .caret {
    display: grid;
    place-items: center;
    width: 36px;
    height: 48px;
    padding: 0 0 0 var(--space-sm);
    border: none;
    background: none;
    color: inherit;
  }

  .control :global(.round) {
    background: none;
    color: inherit;
  }
</style>
