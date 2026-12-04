<script lang="ts">
  import type { Snippet } from 'svelte';
  import { X } from '@lucide/svelte';
  import Icon from '$ui/Icon.svelte';

  interface Props {
    title: string;
    closeLabel: string;
    onclose: () => void;
    children: Snippet;
  }

  let { title, closeLabel, onclose, children }: Props = $props();

  function key(event: KeyboardEvent) {
    if (event.key === 'Escape') onclose();
  }
</script>

<svelte:window onkeydown={key} />

<div class="backdrop">
  <div class="modal" role="dialog" aria-modal="true" aria-label={title}>
    <header>
      <h2>{title}</h2>
      <button class="close" aria-label={closeLabel} title={closeLabel} onclick={onclose}>
        <Icon icon={X} size={18} />
      </button>
    </header>
    {@render children()}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: grid;
    place-items: center;
    background: color-mix(in srgb, var(--color-bg-canvas) 70%, transparent);
  }

  .modal {
    width: min(800px, 100% - var(--space-2xl));
    padding: var(--space-xl) var(--space-xl) var(--space-xl) var(--space-lg);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-xl);
    background: var(--color-bg-raised);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 0 0 var(--space-xl) var(--space-lg);
  }

  h2 {
    margin: 0;
    font: var(--text-title);
  }

  .close {
    display: grid;
    padding: var(--space-xs);
    border: none;
    background: none;
    color: var(--color-text-primary);
  }
</style>
