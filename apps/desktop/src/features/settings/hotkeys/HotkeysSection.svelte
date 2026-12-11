<script lang="ts">
  import { matchesQuery } from '$src/shared/text/matchesQuery';
  import SectionTitle from '$src/shared/ui/SectionTitle.svelte';
  import { Plus, RotateCcw, SearchX } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { Hotkey } from '$src/shared/bindings/Hotkey';
  import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
  import type { KeyCombo } from '$src/shared/bindings/KeyCombo';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { Source } from '$src/shared/bindings/Source';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import { acceleratorOf } from '../../hotkeys/accelerator';
  import { conflictOf } from '../../hotkeys/conflictOf';
  import { HotkeyGroup } from '../../hotkeys/HotkeyGroup';
  import type { HotkeyRow } from '../../hotkeys/HotkeyRow';
  import { hotkeyInfo } from '../../hotkeys/hotkeyCatalog';
  import { hotkeySections } from '../../hotkeys/hotkeySections';
  import { sameTarget, targetKey } from '../../hotkeys/sameTarget';
  import { withBindings } from '../../hotkeys/withBindings';
  import ComboChip from './ComboChip.svelte';
  import { balanceColumns } from './balanceColumns';

  interface Props {
    hotkeys: Hotkey[];
    defaults: Hotkey[];
    sources: readonly Source[];
    scenes?: readonly Scene[];
    transitions?: Transitions;
  }

  /** The combination being recorded: a new one for the action, or the one at `index`. */
  interface Recording {
    target: HotkeyTarget;
    index: number | null;
  }

  let { hotkeys = $bindable(), defaults, sources, scenes = [], transitions }: Props = $props();
  const ESCAPE = 'Escape';
  const filters: readonly { value: HotkeyGroup; label: MessageKey }[] = [
    { value: HotkeyGroup.Output, label: 'hotkeys.filter.output' },
    { value: HotkeyGroup.Scenes, label: 'hotkeys.filter.scenes' },
    { value: HotkeyGroup.Audio, label: 'hotkeys.group.audio' },
    { value: HotkeyGroup.Sources, label: 'hotkeys.filter.sources' },
    { value: HotkeyGroup.Chat, label: 'hotkeys.group.chat' },
  ];

  let query = $state('');
  let group = $state<HotkeyGroup | null>(null);
  let recording = $state<Recording | null>(null);

  const sections = $derived.by(() => {
    const shown = (row: HotkeyRow) =>
      (group === null || hotkeyInfo(row.target).group === group) &&
      matchesQuery(row.fullLabel, query);
    return hotkeySections({ sources, scenes, transitions })
      .map((section) => ({ ...section, rows: section.rows.filter(shown) }))
      .filter((section) => section.rows.length > 0);
  });
  const columns = $derived(balanceColumns(sections));
  const labels = $derived(
    new Map(
      hotkeySections({ sources, scenes, transitions }).flatMap((s) =>
        s.rows.map((row) => [targetKey(row.target), row.fullLabel] as const),
      ),
    ),
  );

  const bindingsOf = (target: HotkeyTarget) =>
    hotkeys.find((h) => sameTarget(h.target, target))?.bindings ?? [];

  function clashOf(target: HotkeyTarget, combo: KeyCombo): string | null {
    const other = conflictOf({ target, bindings: [combo] }, hotkeys);
    return other ? (labels.get(targetKey(other)) ?? t(hotkeyInfo(other).label)) : null;
  }

  const isRecording = (target: HotkeyTarget, index: number | null) =>
    recording !== null && recording.index === index && sameTarget(recording.target, target);

  function remove(target: HotkeyTarget, index: number) {
    hotkeys = withBindings(
      hotkeys,
      target,
      bindingsOf(target).filter((_, i) => i !== index),
    );
  }

  function onkeydown(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    if (event.key === ESCAPE) {
      recording = null;
      return;
    }
    const pressed = acceleratorOf(event);
    if (!pressed) return;
    const { target, index } = recording;
    const current = bindingsOf(target);
    const next =
      index === null ? [...current, pressed] : current.map((c, i) => (i === index ? pressed : c));
    hotkeys = withBindings(hotkeys, target, next);
    recording = null;
  }
</script>

<svelte:window {onkeydown} />

<SectionTitle text={t('settings.hotkeys')} />
<div class="toolbar">
  <span class="search">
    <Field bind:value={query} label={t('hotkeys.search')} placeholder={t('hotkeys.search')} />
  </span>
  <button class="chip" class:on={group === null} onclick={() => (group = null)}>
    {t('hotkeys.group.all')}
  </button>
  {#each filters as filter (filter.value)}
    <button class="chip" class:on={group === filter.value} onclick={() => (group = filter.value)}>
      {t(filter.label)}
    </button>
  {/each}
  <Button onclick={() => (hotkeys = defaults)}>
    <Icon icon={RotateCcw} />{t('hotkeys.reset')}
  </Button>
</div>

<div class="table" role="table" aria-label={t('settings.hotkeys')}>
  <div class="head" role="row">
    <span class="pair" role="none">
      <span role="columnheader">{t('hotkeys.action')}</span>
      <span role="columnheader">{t('hotkeys.keys')}</span>
    </span>
    {#if columns[1].length > 0}
      <span class="pair" aria-hidden="true">
        <span>{t('hotkeys.action')}</span>
        <span>{t('hotkeys.keys')}</span>
      </span>
    {/if}
  </div>
  {#if sections.length === 0}
    <p class="empty"><Icon icon={SearchX} size={16} />{t('hotkeys.none')}</p>
  {:else}
    <div class="sections">
      {#each columns as column, side (side)}
        <div class="column">
          {#each column as section (section.key)}
            <section
              role={section.continued ? 'none' : 'rowgroup'}
              aria-label={section.continued ? undefined : section.heading}
            >
              {#if section.continued}
                <span class="heading ghost" aria-hidden="true">{section.heading}</span>
              {:else}
                <h3 class="heading">{section.heading}</h3>
              {/if}
              {#each section.rows as row (targetKey(row.target))}
                {@const bindings = bindingsOf(row.target)}
                <div class="row" role="row">
                  <span class="action" role="cell">
                    <Icon icon={hotkeyInfo(row.target).icon} size={14} />{row.label}
                  </span>
                  <span class="keys" role="cell">
                    {#if bindings.length === 0 && !isRecording(row.target, null)}
                      <span class="unset" role="img" aria-label={t('hotkeys.unset')}>–</span>
                    {/if}
                    {#each bindings as combo, index (combo)}
                      <ComboChip
                        {combo}
                        action={row.fullLabel}
                        recording={isRecording(row.target, index)}
                        clash={clashOf(row.target, combo)}
                        onrecord={() => (recording = { target: row.target, index })}
                        onremove={() => remove(row.target, index)}
                      />
                    {/each}
                    {#if isRecording(row.target, null)}
                      <span class="pressing">{t('hotkeys.press')}</span>
                    {/if}
                    <button
                      class="add"
                      aria-label={`${t('hotkeys.add')} · ${row.fullLabel}`}
                      title={t('hotkeys.add')}
                      onclick={() => (recording = { target: row.target, index: null })}
                    >
                      <Icon icon={Plus} size={12} />
                    </button>
                  </span>
                </div>
              {/each}
            </section>
          {/each}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin-bottom: var(--space-lg);
  }

  .search {
    display: flex;
    flex: 1;
  }

  .search :global(.field) {
    flex: 1;
  }

  .chip {
    height: 28px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-full);
    background: var(--color-bg-raised);
    color: var(--color-text-secondary);
    font: var(--text-label);
    cursor: pointer;
  }

  .chip.on {
    border-color: color-mix(in srgb, var(--color-accent-default) 50%, transparent);
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
  }

  .head {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    column-gap: var(--space-xl);
    padding: var(--space-md);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-md);
  }

  .sections {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    column-gap: var(--space-xl);
    align-items: start;
    padding: 0 var(--space-md);
  }

  .heading {
    display: block;
    margin: var(--space-md) 0 var(--space-xs);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .ghost {
    visibility: hidden;
  }

  .row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    align-items: center;
    gap: var(--space-md);
    min-height: 28px;
    border-bottom: 1px solid var(--color-border-subtle);
  }

  .action {
    display: inline-flex;
    align-items: center;
    gap: var(--space-sm);
    font: var(--text-body);
  }

  .keys {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-xs);
    padding: var(--space-xs) 0;
  }

  .unset {
    color: var(--color-text-tertiary);
    font: var(--text-label);
  }

  .pressing {
    color: var(--color-accent-default);
    font: var(--text-label);
  }

  .add {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-sm);
    background: var(--color-bg-raised);
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  .add:hover {
    background: var(--color-bg-hover);
    color: var(--color-text-primary);
  }

  .empty {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    padding: var(--space-xl);
    color: var(--color-text-tertiary);
    font: var(--text-label);
  }
</style>
