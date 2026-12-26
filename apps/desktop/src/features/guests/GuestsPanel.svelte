<script lang="ts">
  import { Check, Copy, LoaderCircle, RotateCw, UserRound, X } from '@lucide/svelte';
  import Badge from '$src/shared/ui/Badge.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { COPIED_FEEDBACK_MS } from './COPIED_FEEDBACK_MS';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { GuestOptions } from '$src/shared/bindings/GuestOptions';
  import type { GuestSettings } from '$src/shared/bindings/GuestSettings';
  import type { RoomSettings } from '$src/shared/bindings/RoomSettings';
  import { SettingsSection } from '../settings/SettingsSection';
  import { openSettings, studio } from '../studio/studioStore.svelte';
  import { editedSceneId } from '../studio/editedSceneId';
  import { setups } from '../setups/setupStore.svelte';
  import { addGuestToScene } from './addGuestToScene';
  import { guestInScene } from './guestInScene';
  import GuestCard from './GuestCard.svelte';
  import GuestOptionRow from './GuestOptionRow.svelte';
  import {
    admitGuest,
    admitted,
    guests,
    openGuests,
    removeGuest,
    setGuestSettings,
    waiting,
  } from './guestsStore.svelte';
  import { initials } from './initials';

  interface Props {
    settings: GuestSettings;
  }

  let { settings }: Props = $props();
  const roomRows: readonly { key: keyof RoomSettings; label: MessageKey }[] = [
    { key: 'waitingRoom', label: 'guests.waitingRoom' },
    { key: 'allowAudioOnly', label: 'guests.allowAudioOnly' },
  ];

  function onadd(slot: number, name: string): (() => void) | undefined {
    const collection = setups.active?.scenes;
    if (!collection) return undefined;
    const scene = editedSceneId(collection, studio.studioMode, studio.canvas);
    if (guestInScene(collection, scene, slot)) return undefined;
    return () => void addGuestToScene(collection, scene, slot, name);
  }

  function setSlot(slot: number, options: GuestOptions) {
    const slots = settings.slots.map((o, i) => (i === slot - 1 ? options : o));
    void setGuestSettings({ ...settings, slots: slots as GuestSettings['slots'] });
  }

  let copied = $state(false);
  let copiedTimer: ReturnType<typeof setTimeout> | undefined;

  function copy() {
    if (!guests.invite) return;
    void navigator.clipboard.writeText(guests.invite.url).then(() => {
      clearTimeout(copiedTimer);
      copied = true;
      copiedTimer = setTimeout(() => (copied = false), COPIED_FEEDBACK_MS);
    });
  }
</script>

<div class="panel">
  <section class="card" aria-label={t('guests.invite')}>
    <header class="head">
      <h3>{t('guests.invite')}</h3>
      {#if guests.invite?.tunneled}
        <span class="status online">{t('guests.internet')}</span>
      {:else if guests.invite}
        <span class="status local">{t('guests.localOnly')}</span>
      {/if}
    </header>
    {#if guests.invite}
      <div class="link">
        <span class="url">{guests.invite.url}</span>
        <Button variant="primary" onclick={copy}>
          <Icon icon={copied ? Check : Copy} />{t(copied ? 'guests.copied' : 'guests.copy')}
        </Button>
      </div>
      {#if !guests.invite.tunneled}
        <button class="configure" onclick={() => openSettings(SettingsSection.Advanced)}>
          {t('guests.setupCloudflare')}
        </button>
      {/if}
    {:else if guests.failed}
      <div class="failed">
        <span>{t('guests.openFailed')}</span>
        <Button onclick={openGuests}><Icon icon={RotateCw} />{t('guests.retry')}</Button>
      </div>
    {:else}
      <p class="preparing"><Icon icon={LoaderCircle} size={14} />{t('guests.preparing')}</p>
    {/if}
    {#each roomRows as row (row.key)}
      <GuestOptionRow
        label={t(row.label)}
        checked={settings.room[row.key]}
        onchange={(value) =>
          setGuestSettings({ ...settings, room: { ...settings.room, [row.key]: value } })}
      />
    {/each}
  </section>

  {#if waiting().length > 0}
    <section aria-label={t('guests.waiting')}>
      <h3 class="heading">{t('guests.waiting')}<Badge tone="warning">{waiting().length}</Badge></h3>
      {#each waiting() as guest (guest.id)}
        <div class="waiting">
          <span class="avatar">{initials(guest.name)}</span>
          <span class="who">
            <span class="name">{guest.name}</span>
            <span class="agent">{guest.agent}</span>
          </span>
          <IconButton icon={X} label={t('guests.reject')} onclick={() => removeGuest(guest.id)} />
          <IconButton icon={Check} label={t('guests.admit')} onclick={() => admitGuest(guest.id)} />
        </div>
      {/each}
    </section>
  {/if}

  <section class="studio" aria-label={t('guests.inStudio')}>
    <h3 class="heading spread">
      {t('guests.inStudio')}
      <span class="count">
        {t('guests.count', { count: admitted().length, max: settings.slots.length })}
      </span>
    </h3>
    {#each admitted() as guest, index (guest.id)}
      {#if guest.slot}
        <GuestCard
          {guest}
          open={index === 0}
          options={settings.slots[guest.slot - 1] ?? settings.slots[0]}
          onchange={(options) => guest.slot && setSlot(guest.slot, options)}
          onadd={onadd(guest.slot, guest.name)}
        />
      {/if}
    {:else}
      <p class="empty"><Icon icon={UserRound} size={18} />{t('guests.none')}</p>
    {/each}
  </section>
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    flex: 1;
    min-height: 0;
    padding: var(--space-md);
    overflow-y: auto;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .card {
    padding: var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .head,
  .spread {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h3 {
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .heading {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .status {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    font: var(--text-caption);
  }

  .status::before {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentcolor;
    content: '';
  }

  .online {
    color: var(--color-success-default);
  }

  .local {
    color: var(--color-warning-default);
  }

  .link {
    display: flex;
    gap: var(--space-sm);
  }

  .url {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    padding: var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    font: var(--text-mono-small);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .configure {
    align-self: flex-start;
    padding: 0;
    border: none;
    background: none;
    color: var(--color-accent-default);
    font: var(--text-label);
    cursor: pointer;
  }

  .preparing,
  .empty {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-body);
  }

  .failed {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-sm);
    color: var(--color-warning-default);
    font: var(--text-body);
  }

  .preparing :global(svg) {
    animation: spin 1s linear infinite;
  }

  .empty {
    flex-direction: column;
    padding: var(--space-lg);
    border: 1px dashed var(--color-border-default);
    border-radius: var(--radius-md);
  }

  .waiting {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .avatar {
    display: grid;
    flex: none;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: var(--color-kind-record-subtle);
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

  .agent {
    overflow: hidden;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    text-transform: none;
  }
</style>
