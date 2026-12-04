<script lang="ts">
  import { ChevronDown, Plus } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { Guest } from '$src/shared/bindings/Guest';
  import type { GuestOptions } from '$src/shared/bindings/GuestOptions';
  import GuestOptionRow from './GuestOptionRow.svelte';
  import { removeGuest } from './guestsStore.svelte';

  interface Props {
    guest: Guest;
    options: GuestOptions;
    open: boolean;
    onchange: (options: GuestOptions) => void;
    onadd?: () => void;
  }

  let { guest, options, open, onchange, onadd }: Props = $props();

  function add(event: MouseEvent) {
    event.preventDefault();
    onadd?.();
  }
  const rows: readonly { key: keyof GuestOptions; label: MessageKey; hint: MessageKey }[] = [
    { key: 'returnFeed', label: 'guests.returnFeed', hint: 'guests.returnFeed.hint' },
    { key: 'iso', label: 'guests.iso', hint: 'guests.iso.hint' },
    { key: 'mixMinus', label: 'guests.mixMinus', hint: 'guests.mixMinus.hint' },
  ];
</script>

<details class="card" {open} aria-label={guest.name}>
  <summary>
    <span class="slot">{guest.slot}</span>
    <span class="who">
      <span class="name">{guest.name}</span>
      <span class="meta">{guest.audioOnly ? t('guests.audioOnly') : guest.agent}</span>
    </span>
    {#if onadd}
      <button class="add" onclick={add}>
        <Icon icon={Plus} size={14} />{t('guests.addToScene')}
      </button>
    {/if}
    <span class="chevron"><Icon icon={ChevronDown} size={14} /></span>
    <span class="dot"></span>
  </summary>
  <div class="body">
    {#each rows as row (row.key)}
      <GuestOptionRow
        label={t(row.label)}
        hint={t(row.hint)}
        checked={options[row.key]}
        onchange={(value) => onchange({ ...options, [row.key]: value })}
      />
    {/each}
    <button class="remove" onclick={() => removeGuest(guest.id)}>{t('guests.remove')}</button>
  </div>
</details>

<style>
  .card {
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  summary {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-md);
    list-style: none;
    cursor: pointer;
  }

  summary::-webkit-details-marker {
    display: none;
  }

  .slot {
    display: grid;
    flex: none;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: var(--radius-sm);
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
    font: var(--text-label);
  }

  .who {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  .name {
    font: var(--text-body-strong);
  }

  .meta {
    overflow: hidden;
    color: var(--color-text-tertiary);
    font: var(--text-mono-small);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .add {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-xs);
    height: 26px;
    padding: 0 var(--space-sm);
    border: none;
    border-radius: var(--radius-sm);
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
    font: var(--text-label);
    cursor: pointer;
  }

  .chevron {
    display: inline-flex;
    color: var(--color-text-tertiary);
  }

  .card[open] .chevron {
    visibility: hidden;
  }

  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--color-success-default);
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    padding: 0 var(--space-md) var(--space-md);
  }

  .remove {
    align-self: flex-start;
    padding: 0;
    border: none;
    background: none;
    color: var(--color-live-default);
    font: var(--text-label);
    cursor: pointer;
  }
</style>
