<script lang="ts" generics="T extends string">
  import Icon from './Icon.svelte';
  import type { Tab } from './Tab';

  interface Props {
    value: T;
    tabs: readonly Tab<T>[];
  }

  let { value = $bindable(), tabs }: Props = $props();
</script>

<nav class="tabs">
  {#each tabs as tab (tab.id)}
    <button
      class:on={value === tab.id}
      aria-current={value === tab.id}
      onclick={() => (value = tab.id)}
    >
      <Icon icon={tab.icon} size={14} />{tab.label}
    </button>
  {/each}
</nav>

<style>
  .tabs {
    display: flex;
    gap: var(--space-lg);
    margin-bottom: var(--space-lg);
    border-bottom: 1px solid var(--color-border-subtle);
  }

  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    height: 36px;
    padding: 0;
    border: none;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--color-text-secondary);
    font: var(--text-label);
    cursor: pointer;
  }

  .on {
    border-bottom-color: var(--color-accent-default);
    color: var(--color-text-primary);
    font-weight: 600;
  }
</style>
