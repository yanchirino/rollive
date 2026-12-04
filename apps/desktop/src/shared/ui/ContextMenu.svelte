<script lang="ts">
  import { clamp } from '../math/clamp';
  import MenuList from './MenuList.svelte';
  import type { MenuItem } from './MenuItem';
  import { closeContextMenu, contextMenu } from './contextMenuStore.svelte';

  let anchor = $state<HTMLDivElement>();
  let shift = $state({ x: 0, y: 0 });

  $effect(() => {
    const menu = contextMenu.open;
    if (!menu || !anchor) return;
    const { width, height } = anchor.getBoundingClientRect();
    shift = {
      x: Math.min(0, window.innerWidth - menu.x - width),
      y: clamp(window.innerHeight - menu.y - height, -menu.y, 0),
    };
  });

  function choose(item: MenuItem) {
    closeContextMenu();
    item.onselect?.();
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') closeContextMenu();
  }
</script>

<svelte:window onpointerdown={closeContextMenu} {onkeydown} onblur={closeContextMenu} />

{#if contextMenu.open}
  {@const menu = contextMenu.open}
  <div
    bind:this={anchor}
    class="anchor"
    role="presentation"
    style:left="{menu.x + shift.x}px"
    style:top="{menu.y + shift.y}px"
    onpointerdown={(e) => e.stopPropagation()}
  >
    <MenuList items={menu.items} onchoose={choose} />
  </div>
{/if}

<style>
  .anchor {
    position: fixed;
    z-index: 200;
  }
</style>
