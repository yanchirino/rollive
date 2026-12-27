<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  import { FormRowLayout } from './FormRowLayout';

  interface Props {
    label: string;
    icon?: LucideIcon;
    layout?: FormRowLayout;
    children: Snippet;
  }

  let { label, icon, layout = FormRowLayout.Form, children }: Props = $props();
</script>

<div class="row {layout}">
  {#if icon}<span class="icon"><Icon {icon} /></span>{/if}
  <span class="label">{label}</span>
  <div class="control">{@render children()}</div>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-md);
  }

  .icon {
    display: grid;
    flex: none;
    color: var(--color-text-secondary);
  }

  .control {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-width: 0;
  }

  .form {
    min-height: 32px;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .form .label {
    flex: none;
    width: 160px;
  }

  .form .control {
    flex: 1;
    justify-content: flex-end;
  }

  .form .control > :global(select),
  .form .control > :global(.field),
  .form .control > :global(label) {
    flex: 1;
    min-width: 0;
  }

  .compact {
    min-height: 32px;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .compact .label {
    flex: 1;
    min-width: 0;
  }

  .compact .control {
    flex: none;
  }

  .property {
    display: grid;
    grid-template-columns: 200px 1fr;
    min-height: 32px;
  }

  .property .label {
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .setting {
    min-height: 56px;
    padding: 0 14px;
  }

  .setting + :global(.setting) {
    border-top: 1px solid var(--color-border-subtle);
  }

  .setting .label {
    flex: 1;
    font: var(--text-body);
  }

  .setting .control {
    flex: none;
    max-width: 60%;
  }
</style>
