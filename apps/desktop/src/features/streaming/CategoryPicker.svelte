<script lang="ts">
  import { operate } from '$src/shared/ipc/operate';
  import { clickOutside } from '$src/shared/ui/clickOutside';
  import { popover } from '$src/shared/ui/popover';
  import { Check, ChevronDown } from '@lucide/svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Platform } from '$src/shared/bindings/Platform';
  import type { PlatformCategory } from '$src/shared/bindings/PlatformCategory';
  import { CategorySearch } from './CategorySearch';
  import { platformNames } from './platforms';

  interface Props {
    platform: Platform;
    value: PlatformCategory | undefined;
    onchange: (category: PlatformCategory | undefined) => void;
  }

  let { platform, value, onchange }: Props = $props();
  const SEARCH_DELAY_MS = 250;
  let open = $state(false);
  let width = $state(0);
  let query = $state('');
  let found = $state<PlatformCategory[]>([]);
  let search = $state(CategorySearch.Idle);
  const label = $derived(t('dest.category', { name: platformNames[platform] }));

  // YouTube has a short fixed list, shown whole; Twitch and Kick catalogs are searched.
  const listed = $derived(platform === 'youtube');

  $effect(() => {
    const text = query.trim();
    if (!open || (!text && !listed)) {
      found = [];
      search = CategorySearch.Idle;
      return;
    }
    search = CategorySearch.Searching;
    let current = true;
    const timer = setTimeout(() => {
      operate('search_categories', { platform, query: text }).then(
        (list) => {
          if (!current) return;
          found = list;
          search = CategorySearch.Done;
        },
        () => {
          if (current) search = CategorySearch.Failed;
        },
      );
    }, SEARCH_DELAY_MS);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  function choose(category: PlatformCategory | undefined) {
    open = false;
    onchange(category);
  }
</script>

<div class="picker" bind:clientWidth={width} use:clickOutside={() => (open = false)}>
  <button
    class="trigger"
    aria-label={label}
    aria-haspopup="listbox"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <span class="value">{value?.name ?? t('dest.noCategory')}</span>
    <Icon icon={ChevronDown} size={12} />
  </button>
  {#if open}
    <div class="popover" style:width="{width}px" use:popover>
      <Field
        bind:value={query}
        label={t('dest.searchCategory')}
        placeholder={t('dest.searchCategory')}
        type="search"
        focus
      />
      {#if search === CategorySearch.Searching}
        <span class="note">{t('dest.searching')}</span>
      {:else if search === CategorySearch.Failed}
        <span class="note failed">{t('dest.searchFailed')}</span>
      {:else if search === CategorySearch.Done && found.length === 0}
        <span class="note">{t('dest.noResults')}</span>
      {/if}
      <div role="listbox" aria-label={label}>
        {#each found as category (category.id)}
          <button
            role="option"
            aria-selected={category.id === value?.id}
            onclick={() => choose(category)}
          >
            {category.name}{#if category.id === value?.id}<Icon icon={Check} size={14} />{/if}
          </button>
        {/each}
        <button role="option" class="none" aria-selected={!value} onclick={() => choose(undefined)}>
          {t('dest.noCategory')}
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
  }

  .trigger {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-sm);
    width: 100%;
    height: 26px;
    padding: 0 var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-sm);
    background: var(--color-bg-canvas);
    color: var(--color-text-secondary);
    font: var(--text-label);
    cursor: pointer;
  }

  .value {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .popover {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    max-height: 320px;
    overflow-y: auto;
    padding: var(--space-xs);
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    box-shadow: var(--shadow-popover);
  }

  [role='option'] {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    height: 30px;
    padding: 0 var(--space-md);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    font: var(--text-body);
    text-align: left;
    cursor: pointer;
  }

  [role='option']:hover,
  [aria-selected='true'] {
    background: var(--color-bg-hover);
  }

  .none {
    color: var(--color-text-tertiary);
  }

  .note {
    padding: var(--space-xs) var(--space-md);
    color: var(--color-text-tertiary);
    font: var(--text-label);
  }

  .failed {
    color: var(--color-warning-default);
  }
</style>
