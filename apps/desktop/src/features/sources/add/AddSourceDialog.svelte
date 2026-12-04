<script lang="ts">
  import { matchesQuery } from '$src/shared/text/matchesQuery';
  import { Plus, Puzzle, Search } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import { applySceneCommand } from '../../setups/setupStore.svelte';
  import { DEFAULT_CONFIG, type SourceConfig } from './SourceConfig';
  import { SourceCategory } from './SourceCategory';
  import SourceConfigForm from './SourceConfigForm.svelte';
  import type { SourceTypeId } from './SourceTypeId';
  import { buildKind } from './buildKind';
  import { browserAvailable } from '../browser/browserAvailable';
  import { inSlot } from '../../guests/guestsStore.svelte';
  import { isComplete } from './isComplete';
  import { typeOfKind } from './typeOfKind';
  import { categoryLabels, sourceTypes } from './sourceTypes';
  import { listedScenes } from '../../scenes/listedScenes';
  import { wouldCycle } from '../../scenes/wouldCycle';
  import { COLOR_SOURCE_DEFAULTS } from './COLOR_SOURCE_DEFAULTS';
  import type { Manifest } from '$src/shared/bindings/Manifest';
  import { enabledExtensions } from '../../extensions/extensionsStore.svelte';
  import { defaultProperties } from '../../extensions/defaultProperties';

  interface Props {
    collection: SceneCollection;
    target: Scene;
    onclose: () => void;
  }

  let { collection, target, onclose }: Props = $props();
  let category = $state<SourceCategory>(SourceCategory.All);
  let query = $state('');
  let type = $state<SourceTypeId>('display');
  let mode = $state<'create' | 'existing'>('create');
  let name = $state('');
  let automaticName = '';
  let config = $state<SourceConfig>(structuredClone(DEFAULT_CONFIG));
  let existingId = $state('');

  let browserOn = $state(false);
  void browserAvailable().then((value) => (browserOn = value));
  const offered = $derived(sourceTypes.filter((s) => s.id !== 'browser' || browserOn));

  const categories = Object.values(SourceCategory);
  const nestable = $derived(
    listedScenes(collection).filter((s) => !wouldCycle(collection, target.id, s.id)),
  );
  const shown = $derived(
    offered.filter(
      (s) =>
        (category === SourceCategory.All || s.category === category) &&
        matchesQuery(t(s.label), query),
    ),
  );
  const extensionSources = $derived(
    category === SourceCategory.All
      ? enabledExtensions('source').filter((m) => matchesQuery(m.name, query))
      : [],
  );
  const existing = $derived(
    collection.sources.filter(
      (s) =>
        typeOfKind(s.kind) === type &&
        (s.kind.type !== 'scene' || !wouldCycle(collection, target.id, s.kind.scene)) &&
        (s.kind.type !== 'extension' || s.kind.extension === config.extension.extension),
    ),
  );
  const valid = $derived(
    mode === 'create' ? name.trim() !== '' && isComplete(type, config) : existingId !== '',
  );

  function count(c: SourceCategory): number {
    return c === SourceCategory.All
      ? offered.length + enabledExtensions('source').length
      : offered.filter((s) => s.category === c).length;
  }

  function choose(next: SourceTypeId) {
    type = next;
    const label = sourceTypes.find((s) => s.id === next)?.label;
    const sameKind = collection.sources.filter((s) => typeOfKind(s.kind) === next).length;
    name = label ? `${t(label)} ${sameKind + 1}` : '';
    automaticName = name;
    config = {
      ...structuredClone(DEFAULT_CONFIG),
      scene: nestable[0]?.id ?? '',
      captureMethod: next === 'window' ? 'window' : 'display',
      ...(next === 'color' ? COLOR_SOURCE_DEFAULTS : {}),
    };
    existingId = existing[0]?.id ?? '';
    mode = 'create';
  }

  function chooseExtension(manifest: Manifest) {
    type = 'extension';
    const same = collection.sources.filter(
      (s) => s.kind.type === 'extension' && s.kind.extension === manifest.id,
    );
    name = `${manifest.name} ${same.length + 1}`;
    config = {
      ...structuredClone(DEFAULT_CONFIG),
      extension: { extension: manifest.id, properties: defaultProperties(manifest) },
    };
    existingId = same[0]?.id ?? '';
    mode = 'create';
  }

  const modes = $derived([
    { value: 'create' as const, label: t('add.create') },
    { value: 'existing' as const, label: t('add.existing', { n: existing.length }) },
  ]);

  choose('display');

  async function submit() {
    if (!valid) return;
    if (mode === 'create') {
      await applySceneCommand({
        op: 'addSource',
        scene: target.id,
        name:
          (type === 'remoteGuest' && name === automaticName && inSlot(config.slot)?.name) ||
          name.trim(),
        kind: buildKind(type, config),
      });
    } else {
      await applySceneCommand({ op: 'addReference', scene: target.id, source: existingId });
    }
    onclose();
  }
</script>

<Window title={t('add.title', { scene: target.name })} width={1040} {onclose}>
  <div class="layout">
    <nav class="categories">
      {#each categories as c (c)}
        <button class:on={category === c} onclick={() => (category = c)}>
          <span>{t(categoryLabels[c])}</span><span class="count">{count(c)}</span>
        </button>
      {/each}
    </nav>
    <section class="main">
      <div class="search">
        <Icon icon={Search} size={14} />
        <Field
          bind:value={query}
          label={t('add.search')}
          placeholder={t('add.search')}
          type="search"
        />
      </div>
      <div class="grid">
        {#each shown as s (s.id)}
          <button class="type" class:on={type === s.id} onclick={() => choose(s.id)}>
            <span class="tile"><Icon icon={s.icon} /></span>
            <span class="text"><strong>{t(s.label)}</strong><small>{t(s.description)}</small></span>
          </button>
        {/each}
        {#each extensionSources as m (m.id)}
          <button
            class="type"
            class:on={type === 'extension' && config.extension.extension === m.id}
            onclick={() => chooseExtension(m)}
          >
            <span class="tile"><Icon icon={Puzzle} /></span>
            <span class="text"><strong>{m.name}</strong><small>{m.version}</small></span>
          </button>
        {/each}
      </div>
      <div class="config">
        {#if existing.length > 0}
          <Segmented options={modes} bind:value={mode} label={t('add.mode')} />
        {/if}
        {#if mode === 'create'}
          <label class="field">
            <span>{t('add.name')}</span>
            <Field bind:value={name} label={t('add.name')} />
          </label>
          <SourceConfigForm {type} bind:config scenes={nestable} />
        {:else}
          <label class="field">
            <span>{t('add.source')}</span>
            <Select
              bind:value={existingId}
              label={t('add.source')}
              options={existing.map((s) => ({ value: s.id, label: s.name }))}
            />
          </label>
        {/if}
      </div>
    </section>
  </div>

  {#snippet footer()}
    <Button variant="ghost" onclick={onclose}>{t('common.cancel')}</Button>
    <Button variant="primary" disabled={!valid} onclick={submit}>
      <Icon icon={Plus} />{t('add.submit')}
    </Button>
  {/snippet}
</Window>

<style>
  .layout {
    display: grid;
    grid-template-columns: 200px 1fr;
    height: 100%;
  }

  .categories {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--space-md);
    border-right: 1px solid var(--color-border-subtle);
    background: var(--color-bg-surface);
  }

  .categories button {
    display: flex;
    justify-content: space-between;
    height: 32px;
    padding: 0 var(--space-md);
    border: none;
    border-radius: var(--radius-md);
    background: none;
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  .categories button.on {
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
    font-weight: 600;
  }

  .count {
    color: var(--color-text-tertiary);
    font: var(--text-mono-small);
  }

  .main {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    padding: var(--space-xl);
    overflow: auto;
  }

  .search {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    color: var(--color-text-tertiary);
  }

  .search :global(input) {
    flex: 1;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--space-sm);
  }

  .type {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    height: 64px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
    text-align: left;
    cursor: pointer;
  }

  .type.on {
    border-color: color-mix(in srgb, var(--color-accent-default) 60%, transparent);
    background: var(--color-accent-subtle);
  }

  .tile {
    display: grid;
    flex: none;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
  }

  .type.on .tile {
    background: var(--color-accent-default);
    color: var(--color-text-on-accent);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .text strong {
    font: var(--text-body-strong);
  }

  .text small {
    font: var(--text-small);
    color: var(--color-text-tertiary);
  }

  .config {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    max-width: 560px;
    padding: var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  .field {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .field > span {
    flex: none;
    width: 120px;
  }

  .field > :global(:last-child) {
    flex: 1;
    min-width: 0;
  }
</style>
