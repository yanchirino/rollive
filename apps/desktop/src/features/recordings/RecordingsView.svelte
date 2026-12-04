<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import { onMount } from 'svelte';
  import { CalendarX, HardDrive } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import RecordingCard from './RecordingCard.svelte';
  import RecordingDetail from './RecordingDetail.svelte';
  import { localDay } from './localDay';
  import { clampRange } from './clampRange';
  import type { DateRange } from './DateRange';
  import { formatBytes } from '$src/shared/format/formatBytes';
  import { library, loadLibrary } from './recordingsStore.svelte';
  import { visibleRecordings } from './visibleRecordings';

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();
  let range = $state<DateRange>({ from: '', to: '' });
  let selectedPath = $state<string>();

  const now = new Date();
  const today = localDay(now);
  const monday = localDay(
    new Date(now.getFullYear(), now.getMonth(), now.getDate() - ((now.getDay() + 6) % 7)),
  );
  const presets: readonly (DateRange & { label: MessageKey })[] = [
    { from: '', to: '', label: 'recs.filter.all' },
    { from: today, to: today, label: 'recs.filter.today' },
    { from: monday, to: today, label: 'recs.filter.week' },
  ];
  const shown = $derived(visibleRecordings(library.list, range));
  const selected = $derived(shown.find((r) => r.path === selectedPath) ?? shown[0]);

  function edit(bound: keyof DateRange) {
    range = clampRange(range, bound, today);
  }
  const used = $derived(
    library.storage.totalBytes === 0
      ? 0
      : 1 - library.storage.freeBytes / library.storage.totalBytes,
  );

  onMount(() => {
    void loadLibrary();
  });
</script>

{#snippet footer()}
  <Button onclick={onclose}>{t('common.close')}</Button>
{/snippet}

<Window title={t('recs.title')} width={1240} {onclose} {footer}>
  <div class="layout">
    <section class="list">
      <div class="toolbar">
        {#each presets as p (p.label)}
          <button
            class="chip"
            class:on={range.from === p.from && range.to === p.to}
            onclick={() => (range = { from: p.from, to: p.to })}
          >
            {t(p.label)}
          </button>
        {/each}
        <span class="range">
          <Field
            bind:value={range.from}
            label={t('recs.from')}
            type="date"
            max={range.to || today}
            onchange={() => edit('from')}
          />
          <span aria-hidden="true">–</span>
          <Field
            bind:value={range.to}
            label={t('recs.to')}
            type="date"
            min={range.from}
            max={today}
            onchange={() => edit('to')}
          />
        </span>
      </div>
      {#if shown.length > 0}
        <div class="grid">
          {#each shown as info (info.path)}
            <RecordingCard
              {info}
              selected={info === selected}
              onselect={() => (selectedPath = info.path)}
            />
          {/each}
        </div>
      {:else}
        <p class="empty"><Icon icon={CalendarX} size={16} />{t('recs.none')}</p>
      {/if}
      <div class="storage">
        <Icon icon={HardDrive} size={14} />
        <span>{t('recs.storage')}</span>
        <span class="free">
          {t('recs.free', {
            free: formatBytes(library.storage.freeBytes),
            total: formatBytes(library.storage.totalBytes),
          })}
        </span>
        <span class="bar"><span style:width="{used * PERCENT}%"></span></span>
      </div>
    </section>
    {#if selected}<RecordingDetail info={selected} />{/if}
  </div>
</Window>

<style>
  .layout {
    display: grid;
    grid-template-columns: 1fr 440px;
    height: 100%;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    padding: var(--space-xl);
    overflow: auto;
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .range {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    margin-left: auto;
    color: var(--color-text-tertiary);
  }

  .chip {
    height: 28px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-full);
    background: var(--color-bg-surface);
    font: var(--text-label);
    cursor: pointer;
  }

  .chip.on {
    border-color: color-mix(in srgb, var(--color-accent-default) 60%, transparent);
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-md);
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

  .storage {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: var(--space-sm);
    align-items: center;
    margin-top: auto;
    padding: var(--space-md) var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
    font: var(--text-body-strong);
  }

  .free {
    font: var(--text-mono-small);
    color: var(--color-text-tertiary);
  }

  .bar {
    grid-column: 1 / -1;
    height: 4px;
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
  }

  .bar span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--color-accent-default);
  }
</style>
