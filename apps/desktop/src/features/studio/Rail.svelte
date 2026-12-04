<script lang="ts">
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { railItems, settingsItem, type RailItem } from './railItems';
  import { openView, studio } from './studioStore.svelte';
</script>

{#snippet item(entry: RailItem)}
  <Tooltip text={t(entry.label)}>
    <button
      class="item"
      class:active={studio.view === entry.view}
      aria-label={t(entry.label)}
      onclick={() => openView(entry.view)}
    >
      <Icon icon={entry.icon} size={18} />
    </button>
  </Tooltip>
{/snippet}

<nav class="rail" aria-label={t('rail.label')}>
  {#each railItems as entry (entry.view)}{@render item(entry)}{/each}
  <span class="spacer"></span>
  {@render item(settingsItem)}
</nav>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 10px 0 var(--space-lg);
    border-right: 1px solid var(--color-border-subtle);
    background: var(--color-bg-surface);
  }

  .spacer {
    flex: 1;
  }

  .item {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border: none;
    border-radius: var(--radius-md);
    background: none;
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  .item:hover {
    background: var(--color-bg-hover);
    color: var(--color-text-primary);
  }

  .item.active {
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
  }
</style>
