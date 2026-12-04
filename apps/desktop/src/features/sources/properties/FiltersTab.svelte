<script lang="ts">
  import { Eye, EyeOff, GripVertical, Plus, Puzzle, Radio, Trash2 } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { reorderable } from '$src/shared/ui/reorder';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Filter } from '$src/shared/bindings/Filter';
  import type { FilterType } from '$src/shared/bindings/FilterType';
  import type { Source } from '$src/shared/bindings/Source';
  import { previewLayer } from '../../canvas/previewLayers';
  import { applySceneCommand } from '../../setups/setupStore.svelte';
  import FilterEditor from './FilterEditor.svelte';
  import { filterTypes } from './filterTypes';
  import { filterDisplay } from './filterDisplay';
  import { enabledExtensions } from '../../extensions/extensionsStore.svelte';
  import { defaultProperties } from '../../extensions/defaultProperties';
  import { takesExtensionFilters } from '../../extensions/takesExtensionFilters';
  import { availableFilters } from './availableFilters.svelte';
  import { hasAudio } from '../../mixer/hasAudio';
  import { hasVideo } from './hasVideo';

  interface Props {
    source: Source;
  }

  let { source }: Props = $props();
  let selectedId = $state<string | null>(null);
  const selected = $derived(
    source.filters.find((f) => f.id === selectedId) ?? source.filters[0] ?? null,
  );
  const video = $derived(hasVideo(source.kind));
  const audio = $derived(hasAudio(source.kind, source.id));
  const extensionItems = $derived(
    (takesExtensionFilters(source.kind) ? enabledExtensions('filter') : []).map((m, index) => ({
      label: m.name,
      icon: Puzzle,
      separated: index === 0,
      onselect: () =>
        applySceneCommand({
          op: 'addExtensionFilter',
          source: source.id,
          config: { extension: m.id, properties: defaultProperties(m) },
        }),
    })),
  );
  const addItems = $derived(
    (Object.keys(filterTypes) as FilterType[])
      .filter((type) => (filterTypes[type].audio ? audio : video))
      .filter((type) => availableFilters.has(type))
      .map((type) => ({
        label: t(filterTypes[type].label),
        onselect: () => applySceneCommand({ op: 'addFilter', source: source.id, filter: type }),
      }))
      .concat(extensionItems),
  );

  function update(filter: Filter) {
    return applySceneCommand({ op: 'updateFilter', source: source.id, filter });
  }

  function applyRadioVoice() {
    return applySceneCommand({ op: 'applyPreset', source: source.id, preset: 'radioVoice' });
  }
</script>

{#snippet actions()}
  <div class="actions">
    {#if audio}
      <Tooltip text={t('filters.radioVoice.hint')}>
        <Button variant="ghost" onclick={applyRadioVoice}>
          <Icon icon={Radio} size={14} />{t('filters.radioVoice')}
        </Button>
      </Tooltip>
    {/if}
    <Menu label={t('filters.add')} icon={Plus} items={addItems} labelled />
  </div>
{/snippet}

<div class="tab" class:empty={!selected}>
  <div class="left">
    {#if video}
      <div class="preview" use:previewLayer={() => ({ type: 'focus', source: source.id })}></div>
    {/if}
    {#if selected}
      {@render actions()}
      <ul>
        {#each source.filters as filter, index (filter.id)}
          {@const info = filterDisplay(filter.kind)}
          <li
            class:on={filter.id === selected.id}
            class:off={!filter.enabled}
            use:reorderable={{
              index,
              onmove: (from, to) =>
                applySceneCommand({ op: 'moveFilter', source: source.id, from, to }),
            }}
          >
            <span class="grip" title={t('filters.dragHandle')}>
              <Icon icon={GripVertical} size={14} />
            </span>
            <button class="name" onclick={() => (selectedId = filter.id)}>
              <Icon icon={info.icon} size={14} />{info.name}
            </button>
            <button
              class="ghost"
              aria-label={t('filters.enabled')}
              aria-pressed={filter.enabled}
              onclick={() => update({ ...filter, enabled: !filter.enabled })}
            >
              <Icon icon={filter.enabled ? Eye : EyeOff} size={14} />
            </button>
            <button
              class="ghost remove"
              aria-label={t('filters.remove')}
              onclick={() =>
                applySceneCommand({ op: 'removeFilter', source: source.id, filter: filter.id })}
            >
              <Icon icon={Trash2} size={14} />
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <div class="start">{@render actions()}</div>
    {/if}
  </div>
  {#if selected}<div class="pane"><FilterEditor filter={selected} onchange={update} /></div>{/if}
</div>

<style>
  .tab {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(240px, 320px) 1fr;
    gap: var(--space-lg);
    min-height: 0;
    padding: var(--space-lg);
  }

  .pane {
    min-height: 0;
    overflow-y: auto;
  }

  .tab.empty {
    grid-template-columns: 1fr;
  }

  .left {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    min-width: 0;
    min-height: 0;
  }

  .preview {
    flex: none;
    aspect-ratio: 16 / 9;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
  }

  .empty .preview {
    max-width: 480px;
  }

  .actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-xs);
  }

  .start {
    display: grid;
    place-items: center;
    min-height: 160px;
    border: 1px dashed var(--color-border-default);
    border-radius: var(--radius-lg);
  }

  ul {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 1px;
    min-height: 0;
    margin: 0;
    overflow-y: auto;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    height: 32px;
    padding: 0 var(--space-xs);
    border-radius: var(--radius-md);
  }

  li:hover {
    background: var(--color-bg-hover);
  }

  li.on {
    background: var(--color-accent-subtle);
  }

  .grip {
    display: grid;
    color: var(--color-text-tertiary);
    cursor: grab;
  }

  .name {
    display: inline-flex;
    flex: 1;
    align-items: center;
    gap: var(--space-sm);
    min-width: 0;
    padding: 0;
    overflow: hidden;
    border: none;
    background: none;
    color: var(--color-text-primary);
    font: var(--text-body);
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }

  li.off .name {
    color: var(--color-text-tertiary);
  }

  .ghost {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-tertiary);
    cursor: pointer;
  }

  .ghost:hover {
    color: var(--color-text-primary);
  }

  .remove {
    visibility: hidden;
  }

  li:hover .remove,
  li.on .remove,
  li:focus-within .remove {
    visibility: visible;
  }
</style>
