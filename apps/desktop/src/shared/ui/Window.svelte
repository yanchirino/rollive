<script lang="ts">
  import type { Snippet } from 'svelte';
  import { LAYER_CLIP, LAYER_HOST } from './layerMarks';

  interface Props {
    title: string;
    width?: number;
    /** Fits its content's height instead of the standard window height. */
    compact?: boolean;
    onclose: () => void;
    children: Snippet;
    footer?: Snippet;
  }

  let { title, width = 1120, compact = false, onclose, children, footer }: Props = $props();
  let dialog = $state<HTMLElement>();

  // Only the topmost of nested windows closes, so Escape never dismisses its parent too.
  function onkeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    const open = document.querySelectorAll('[role="dialog"]');
    if (open[open.length - 1] === dialog) onclose();
  }
</script>

<svelte:window {onkeydown} />

<div class="backdrop" data-tauri-drag-region {...{ [LAYER_HOST]: '' }}>
  <div
    class="window"
    class:compact
    bind:this={dialog}
    role="dialog"
    aria-modal="true"
    aria-label={title}
    style:width="{width}px"
  >
    <header>{title}</header>
    <div class="body" {...{ [LAYER_CLIP]: '' }}>{@render children()}</div>
    {#if footer}<footer>{@render footer()}</footer>{/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 45%);
  }

  .backdrop[data-hole] {
    mask:
      linear-gradient(rgb(0 0 0) 0 0) 0 0 / 100% 100% no-repeat,
      linear-gradient(rgb(0 0 0) 0 0) var(--hole-x) var(--hole-y) / var(--hole-w) var(--hole-h)
        no-repeat;
    mask-composite: exclude;
  }

  .window {
    display: flex;
    flex-direction: column;
    max-height: calc(100vh - 80px);
    height: 760px;
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-lg);
    background: var(--color-bg-canvas);
    box-shadow: var(--shadow-window);
    overflow: hidden;
  }

  header {
    flex: none;
    height: 52px;
    text-align: center;
    border-bottom: 1px solid var(--color-border-subtle);
    background: var(--color-bg-surface);
    font: var(--text-heading);
    font-size: 13px;
    line-height: 52px;
  }

  .window.compact {
    height: auto;
  }

  .body {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow: auto;
  }

  footer {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-sm);
    height: 64px;
    padding: 0 var(--space-xl);
    border-top: 1px solid var(--color-border-subtle);
  }
</style>
