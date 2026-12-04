<script lang="ts">
  import { frameRate } from '../settings/video/frameRate';
  import { Copy, Download, Layers, Monitor, Pencil, Plus, Trash2, Upload } from '@lucide/svelte';
  import { ask, open, save } from '@tauri-apps/plugin-dialog';
  import Badge from '$src/shared/ui/Badge.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SetupSummary } from '$src/shared/bindings/SetupSummary';
  import { SETUP_EXTENSION } from './SETUP_EXTENSION';
  import { resolution } from './resolution';
  import NewSetupForm from './NewSetupForm.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { setGuestSettings } from '../guests/guestsStore.svelte';
  import { hasSidePanel, setupKindOptions, setupKinds } from './setupKinds';
  import {
    activateSetup,
    deleteSetup,
    duplicateSetup,
    exportSetup,
    importSetup,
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
  const filters = [{ name: t('setups.fileFilter'), extensions: [SETUP_EXTENSION] }];

  function summaryLine(s: SetupSummary): string {
    return t('setups.summary', {
      scenes: s.scenes,
      resolution: resolution(s.video.outputWidth, s.video.outputHeight),
      fps: frameRate(s.video.frameRate),
    });
  }

  async function choose(name: string) {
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

  async function commitRename(event: SubmitEvent) {
    event.preventDefault();
    if (selected && renaming && renaming !== selected.name) {
      await renameSetup(selected.name, renaming);
      selectedName = renaming;
    }
    renaming = null;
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
      {#each setups.list as summary (summary.name)}
        {@const active = summary.name === setups.active?.name}
        <button class="card" class:active onclick={() => choose(summary.name)}>
          <span class="tile {summary.kind}">
            <Icon icon={setupKinds[summary.kind].icon} />
          </span>
          <span class="text">
            <span class="name">{summary.name}</span>
            <span class="meta">{summaryLine(summary)}</span>
          </span>
          {#if active}<Badge tone="success">{t('setups.active')}</Badge>{/if}
        </button>
      {/each}
      {#if creating}
        <NewSetupForm oncreated={created} oncancel={() => (creating = false)} />
      {:else}
        <Button onclick={() => (creating = true)}>
          <Icon icon={Plus} />{t('setups.new')}
        </Button>
      {/if}
    </section>

    {#if selected}
      <section class="detail">
        <header class="head">
          <div class="title">
            {#if renaming !== null}
              <form onsubmit={commitRename}>
                <Field bind:value={renaming} label={t('setups.rename')} />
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
              {#if hasSidePanel(setups.active.kind)}
                {@const current = setups.active.guests}
                <span class="guests">
                  <Tooltip text={t('setups.guests')} hint={t('setups.guests.hint')}>
                    <span>{t('setups.guests')}</span>
                  </Tooltip>
                  <Toggle
                    checked={current.enabled}
                    label={t('setups.guests')}
                    onchange={(enabled) => setGuestSettings({ ...current, enabled })}
                  />
                </span>
              {/if}
            {/if}
          </div>
          <div class="actions">
            <IconButton
              icon={Pencil}
              label={t('setups.rename')}
              onclick={() => (renaming = selected.name)}
            />
            <IconButton
              icon={Trash2}
              label={t('setups.delete')}
              tone="danger"
              onclick={deleteSelected}
            />
            <Button variant="ghost" onclick={() => duplicateSetup(selected.name)}>
              <Icon icon={Copy} />{t('setups.duplicate')}
            </Button>
            <Button onclick={exportSelected}><Icon icon={Upload} />{t('setups.export')}</Button>
          </div>
        </header>
        <h3 class="section">{t('setups.saves')}</h3>
        <ul class="parts">
          <li>
            <Icon icon={Layers} />
            <span class="part">{t('setups.part.scenes')}</span>
            <span class="detail-text">
              {t('setups.part.scenes.detail', {
                scenes: selected.scenes,
                sources: selected.sources,
              })}
            </span>
          </li>
          <li>
            <Icon icon={Monitor} />
            <span class="part">{t('setups.part.video')}</span>
            <span class="detail-text">
              {t('setups.part.video.detail', {
                base: resolution(selected.video.baseWidth, selected.video.baseHeight),
                output: resolution(selected.video.outputWidth, selected.video.outputHeight),
                fps: frameRate(selected.video.frameRate),
              })}
            </span>
          </li>
        </ul>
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
    padding: var(--space-xl);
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

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .card {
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

  .card:hover {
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
    justify-content: space-between;
    margin-bottom: var(--space-xl);
  }

  h2 {
    margin: 0;
    font: var(--text-title);
  }

  .title {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .guests {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-body);
  }

  .icon:hover {
    background: var(--color-bg-hover);
  }

  .actions {
    display: flex;
    gap: var(--space-sm);
  }

  .parts {
    margin: 0;
    padding: 0;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-raised);
    list-style: none;
  }

  .parts li {
    display: grid;
    grid-template-columns: 16px 170px 1fr;
    gap: var(--space-md);
    align-items: center;
    height: 52px;
    padding: 0 var(--space-lg);
    color: var(--color-accent-default);
  }

  .parts li + li {
    border-top: 1px solid var(--color-border-subtle);
  }

  .part {
    font: var(--text-heading);
    font-size: 13px;
    color: var(--color-text-primary);
  }

  .detail-text {
    font: 400 12px/1.3 var(--font-sans);
    color: var(--color-text-secondary);
  }
</style>
