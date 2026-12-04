<script lang="ts">
  import { FolderOpen } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Filter } from '$src/shared/bindings/Filter';
  import type { FilterKind } from '$src/shared/bindings/FilterKind';
  import { basename } from '$src/shared/files/basename';
  import { pickFile } from '$src/shared/files/pickFile';
  import { FILE_EXTENSIONS } from '../add/FILE_EXTENSIONS';
  import { filterDisplay } from './filterDisplay';
  import ExtensionFields from '../../extensions/ExtensionFields.svelte';
  import { findExtension } from '../../extensions/extensionsStore.svelte';
  import FilterChoices from './FilterChoices.svelte';
  import FilterOptions from './FilterOptions.svelte';
  import FilterSliders from './FilterSliders.svelte';
  import KeyAdjustSliders from './KeyAdjustSliders.svelte';

  interface Props {
    filter: Filter;
    onchange: (filter: Filter) => void;
  }

  let { filter, onchange }: Props = $props();
  const LUT_EXTENSIONS = ['cube', 'png'];
  const info = $derived(filterDisplay(filter.kind));
  const manifest = $derived(
    filter.kind.type === 'extension' ? findExtension(filter.kind.extension) : undefined,
  );

  function edit(change: Partial<FilterKind>) {
    onchange({ ...filter, kind: { ...filter.kind, ...change } as FilterKind });
  }

  async function choosePath(extensions: readonly string[]) {
    const path = await pickFile(extensions);
    if (path) edit({ path });
  }
</script>

<section class="editor" aria-label={info.name}>
  <header>
    <Icon icon={info.icon} size={14} />
    <strong>{info.name}</strong>
    <Toggle
      checked={filter.enabled}
      label={t('filters.enabled')}
      onchange={(enabled) => onchange({ ...filter, enabled })}
    />
  </header>
  {#if filter.kind.type === 'extension'}
    {#if manifest}
      <ExtensionFields
        {manifest}
        properties={filter.kind.properties}
        onchange={(properties) => edit({ properties })}
      />
    {/if}
  {:else if filter.kind.type === 'lut'}
    <Button onclick={() => choosePath(LUT_EXTENSIONS)}>
      <Icon icon={FolderOpen} />{basename(filter.kind.path) || t('filters.chooseLut')}
    </Button>
  {:else if filter.kind.type === 'imageMask'}
    <Button onclick={() => choosePath(FILE_EXTENSIONS.image)}>
      <Icon icon={FolderOpen} />{basename(filter.kind.path) || t('filters.chooseImage')}
    </Button>
  {/if}
  {#if filter.kind.type !== 'extension'}
    <FilterOptions kind={filter.kind} onedit={edit} />
    <FilterChoices kind={filter.kind} onedit={edit} />
    <FilterSliders kind={filter.kind} onedit={edit} />
  {/if}
  {#if filter.kind.type === 'chromaKey' || filter.kind.type === 'colorKey'}
    <KeyAdjustSliders adjust={filter.kind.adjust} onchange={(adjust) => edit({ adjust })} />
  {/if}
</section>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    padding: var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  strong {
    flex: 1;
    font: var(--text-body-strong);
  }
</style>
