<script lang="ts">
  import { frameRate } from '../settings/video/frameRate';
  import { Check, Copy, Download, Pencil, Plus, Trash2, Upload } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import { ask, open, save } from '@tauri-apps/plugin-dialog';
  import Badge from '$src/shared/ui/Badge.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { sortable } from '$src/shared/ui/sortable';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SetupSummary } from '$src/shared/bindings/SetupSummary';
  import { SETUP_EXTENSION } from './SETUP_EXTENSION';
  import { resolution } from './resolution';
  import { streamsVertical } from '../streaming/streamingStore.svelte';
  import NewSetupForm from './NewSetupForm.svelte';
  import SetupParts from './SetupParts.svelte';
  import SetupOptions from './SetupOptions.svelte';
  import { setupKindOptions, setupKinds } from './setupKinds';
  import {
    activateSetup,
    deleteSetup,
    duplicateSetup,
    exportSetup,
    importSetup,
    isNameTaken,
    moveSetup,
    refreshList,
    renameSetup,
    setSetupKind,
    setups,
  } from './setupStore.svelte';

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();
  let selectedName = $state(setups.active?.name ?? setups.list[0]?.name);
  let renaming = $state<string | null>(null);

  const kindOptions = setupKindOptions();

  const selected = $derived(setups.list.find((s) => s.name === selectedName));
  const newName = $derived(renaming?.trim() ?? '');
  const taken = $derived(newName !== selected?.name && isNameTaken(newName));
  const filters = [{ name: t('setups.fileFilter'), extensions: [SETUP_EXTENSION] }];

  function summaryLine(s: SetupSummary): string {
    return t('setups.summary', {
      scenes: s.scenes,
      resolution: resolution(s.video.outputWidth, s.video.outputHeight),
      fps: frameRate(s.video.frameRate),
    });
  }

  // Undoing can add or remove the open setup's vertical canvas.
  onMount(refreshList);

  const isLocked = (s: SetupSummary) =>
    streamsVertical() && !s.vertical && s.name !== setups.active?.name;

  async function choose(name: string) {
    renaming = null;
    selectedName = name;
    await activateSetup(name);
  }

  let creating = $state(false);

  function created(name: string) {
    creating = false;
    selectedName = name;
  }

  async function importFromFile() {
    const file = await open({ filters, multiple: false, directory: false });
    if (file) await importSetup(file);
  }

  async function saveName() {
    const name = newName;
    if (!selected || !name || taken) return;
    if (name !== selected.name) {
      await renameSetup(selected.name, name);
      selectedName = name;
    }
    renaming = null;
  }

  function submitName(event: SubmitEvent) {
    event.preventDefault();
    return saveName();
  }

  async function deleteSelected() {
    if (!selected) return;
    const confirmed = await ask(t('setups.deleteConfirm', { name: selected.name }), {
      kind: 'warning',
      okLabel: t('setups.delete'),
      cancelLabel: t('common.cancel'),
    });
    if (!confirmed) return;
    await deleteSetup(selected.name);
    selectedName = setups.list[0]?.name;
  }

  async function exportSelected() {
    if (!selected) return;
    const file = await save({ filters, defaultPath: `${selected.name}.${SETUP_EXTENSION}` });
    if (file) await exportSetup(selected.name, file);
  }
</script>

<Window title={t('setups.title')} width={1180} {onclose}>
  <div class="layout">
    <section class="list">
      <header class="section">
        <span>{t('setups.mine')}</span>
        <IconButton icon={Download} label={t('setups.import')} onclick={importFromFile} />
      </header>
      <div class="cards" use:sortable={moveSetup}>
        {#each setups.list as summary (summary.name)}
          {@const active = summary.name === setups.active?.name}
          {@const locked = isLocked(summary)}
          {#snippet card()}
            <!-- A disabled button takes no pointer events, so the card could not be dragged. -->
            <button
              class="card"
              class:active
              aria-disabled={locked}
              onclick={() => (locked ? undefined : choose(summary.name))}
            >
              <span class="tile {summary.kind}">
                <Icon icon={setupKinds[summary.kind].icon} />
              </span>
              <span class="text">
                <span class="name">{summary.name}</span>
                <span class="meta">{summaryLine(summary)}</span>
              </span>
              {#if active}<Badge tone="success">{t('setups.active')}</Badge>{/if}
            </button>
          {/snippet}
          <div class="item">
            {#if locked}
              <Tooltip text={t('setups.missesCanvas')}>{@render card()}</Tooltip>
            {:else}
              {@render card()}
            {/if}
          </div>
        {/each}
      </div>
      {#if creating}
        <NewSetupForm oncreated={created} oncancel={() => (creating = false)} />
      {:else}
        {#snippet create()}
          <Button disabled={streamsVertical()} onclick={() => (creating = true)}>
            <Icon icon={Plus} />{t('setups.new')}
          </Button>
        {/snippet}
        {#if streamsVertical()}
          <Tooltip text={t('setups.missesCanvas')}>{@render create()}</Tooltip>
        {:else}
          {@render create()}
        {/if}
      {/if}
    </section>

    {#if selected}
      <section class="detail">
        <header class="head">
          <div class="title">
            {#if renaming !== null}
              <form onsubmit={submitName}>
                <Field
                  bind:value={renaming}
                  label={t('setups.name')}
                  invalid={taken}
                  focus
                  oncancel={() => (renaming = null)}
                />
              </form>
            {:else}
              <h2>{selected.name}</h2>
            {/if}
            {#if selected.name === setups.active?.name}
              <Segmented
                options={kindOptions}
                value={selected.kind}
                label={t('setups.kind')}
                accent
                onchange={setSetupKind}
              />
            {/if}
          </div>
          <div class="actions">
            {#if renaming !== null}
              <IconButton
                icon={Check}
                label={t('common.save')}
                tooltip={taken ? t('setups.nameTaken') : t('common.save')}
                active
                disabled={!newName || taken}
                onclick={saveName}
              />
            {:else}
              <IconButton
                icon={Pencil}
                label={t('setups.rename')}
                onclick={() => (renaming = selected.name)}
              />
            {/if}
            <IconButton icon={Trash2} label={t('setups.delete')} onclick={deleteSelected} />
            <Button variant="ghost" onclick={() => duplicateSetup(selected.name)}>
              <Icon icon={Copy} />{t('setups.duplicate')}
            </Button>
            <Button onclick={exportSelected}><Icon icon={Upload} />{t('setups.export')}</Button>
          </div>
        </header>
        {#if setups.active && selected.name === setups.active.name}
          <h3 class="section">{t('setups.saves')}</h3>
          <SetupParts setup={setups.active} summary={selected} />
          <SetupOptions setup={setups.active} />
        {/if}
      </section>
    {/if}
  </div>

  {#snippet footer()}
    <Button onclick={onclose}>{t('common.close')}</Button>
  {/snippet}
</Window>

<style>
  .layout {
    display: grid;
    grid-template-columns: 340px 1fr;
    gap: var(--space-xl);
    padding: var(--space-xl) var(--space-xl) var(--space-lg);
  }

  .section {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 0 0 var(--space-sm);
    font: var(--text-caption);
    color: var(--color-text-tertiary);
    text-transform: uppercase;
  }

  .list,
  .cards {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .list :global(.anchor) {
    display: flex;
  }

  .list :global(.anchor > .btn) {
    flex: 1;
  }

  .card {
    display: flex;
    flex: 1;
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

  .item {
    display: flex;
  }

  .item > :global(.anchor) {
    flex: 1;
  }

  .card[aria-disabled='true'] {
    opacity: 0.4;
    cursor: default;
  }

  .card:not([aria-disabled='true']):hover {
    background: var(--color-bg-raised);
  }

  .card.active {
    border-color: var(--color-border-strong);
    background: var(--color-bg-raised);
  }

  .tile {
    display: grid;
    flex: none;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: var(--radius-md);
  }

  .tile.stream {
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
  }

  .tile.record {
    background: var(--color-kind-record-subtle);
    color: var(--color-kind-record);
  }

  .tile.call {
    background: var(--color-success-subtle);
    color: var(--color-success-default);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 3px;
  }

  .name {
    font: var(--text-heading);
  }

  .meta {
    font: var(--text-small);
    color: var(--color-text-tertiary);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-md);
    margin-bottom: var(--space-sm);
  }

  h2 {
    min-height: 32px;
    margin: 0;
    font: var(--text-title);
    align-content: center;
  }

  .title {
    display: flex;
    flex: none;
    align-items: flex-start;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .icon:hover {
    background: var(--color-bg-hover);
  }

  .actions {
    display: flex;
    gap: var(--space-sm);
  }
</style>
