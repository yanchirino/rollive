<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';
  import type { Snippet } from 'svelte';
  import Icon from '$src/shared/ui/Icon.svelte';

  interface Props {
    title: string;
    icon?: LucideIcon;
    children: Snippet;
    /** Shown before the title, such as a service logo. */
    lead?: Snippet;
    /** Shown after the title, such as a help button. */
    aside?: Snippet;
  }

  let { title, icon, children, lead, aside }: Props = $props();
</script>

<section class="group" aria-label={title}>
  <header>
    {#if icon}<Icon {icon} size={14} />{/if}
    {@render lead?.()}
    <h3>{title}</h3>
    {@render aside?.()}
  </header>
  <div class="card">{@render children()}</div>
</section>

<style>
  .group {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  header {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    color: var(--color-text-tertiary);
  }

  h3 {
    margin: 0;
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }
</style>
