<script lang="ts">
  import SectionTitle from '$src/shared/ui/SectionTitle.svelte';
  import { Link2, LogOut, Pencil, Plus, Server, Share2, Trash2 } from '@lucide/svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Button from '$src/shared/ui/Button.svelte';
  import HelpLink from '$src/shared/ui/HelpLink.svelte';
  import HelpPopover from '$src/shared/ui/HelpPopover.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Destination } from '$src/shared/bindings/Destination';
  import type { Platform } from '$src/shared/bindings/Platform';
  import { accountOf, loadAccounts } from '../../chat/chatStore.svelte';
  import { accounts, connectAccount, disconnectAccount } from '../../streaming/accountStore.svelte';
  import { studio } from '../../studio/studioStore.svelte';
  import PlatformLogo from '../../streaming/PlatformLogo.svelte';
  import { platformNames, platforms } from '../../streaming/platforms';
  import UpcomingList from '../../streaming/UpcomingList.svelte';
  import type { AccountsDraft } from './AccountsDraft';
  import CustomDestinationEditor from './CustomDestinationEditor.svelte';
  import DestinationEditor from './DestinationEditor.svelte';
  import { SRT_LIMITS } from '$src/shared/bindings/SRT_LIMITS';
  import { streamKeyDocs } from './streamKeyDocs';
  import { transportNames, transportOf } from './transports';

  interface Props {
    draft: AccountsDraft;
  }

  let { draft = $bindable() }: Props = $props();
  let editing = $state<Destination | null>(
    studio.settingsPlatform ? blank(studio.settingsPlatform) : null,
  );
  studio.settingsPlatform = null;

  const ofPlatform = (platform: Platform) =>
    draft.destinations.find((d) => d.platform === platform);
  // A destination added with a key can still be signed in to, keeping its place in setups.
  const keyOnly = (platform: Platform) => accounts.oauth.includes(platform) && !accountOf(platform);
  const custom = $derived(draft.destinations.filter((d) => d.platform === 'custom'));

  function blank(platform: Platform): Destination {
    const name = platform === 'custom' ? '' : platformNames[platform];
    return {
      id: crypto.randomUUID(),
      platform,
      name,
      server: '',
      channel: '',
      protocol: 'rtmp',
      srt: { streamId: '', latencyMs: SRT_LIMITS.defaultLatencyMs },
    };
  }

  function save(destination: Destination, secret: string) {
    const exists = draft.destinations.some((d) => d.id === destination.id);
    draft.destinations = exists
      ? draft.destinations.map((d) => (d.id === destination.id ? destination : d))
      : [...draft.destinations, destination];
    if (secret) draft.keys = { ...draft.keys, [destination.id]: secret };
    editing = null;
  }

  function remove(id: string) {
    draft.destinations = draft.destinations.filter((d) => d.id !== id);
  }

  async function connect(platform: Platform) {
    if (!accounts.oauth.includes(platform)) {
      editing = blank(platform);
      return;
    }
    const linked = await connectAccount(platform);
    await loadAccounts();
    if (linked) save(linked, '');
  }

  async function disconnect(platform: Platform) {
    await disconnectAccount(platform);
    await loadAccounts();
    draft.destinations = draft.destinations.filter((d) => d.platform !== platform);
  }
</script>

{#snippet form(destination: Destination)}
  {#if destination.platform === 'custom'}
    <CustomDestinationEditor {destination} onsave={save} oncancel={() => (editing = null)} />
  {:else}
    <DestinationEditor {destination} onsave={save} oncancel={() => (editing = null)} />
  {/if}
{/snippet}

<SectionTitle text={t('settings.accounts')} />

<h3 class="section"><Icon icon={Share2} size={14} />{t('dest.platforms')}</h3>
{#each platforms as platform (platform)}
  {@const destination = ofPlatform(platform)}
  <div class="card">
    <div class="row">
      <span class="tile"><PlatformLogo {platform} /></span>
      <span class="text">
        <span class="platform">
          <span class="name">{platformNames[platform]}</span>
          <HelpPopover label={t('dest.keyHelp', { name: platformNames[platform] })}>
            <span>{t(streamKeyDocs[platform].where)}</span>
            <HelpLink
              label={t('dest.keyDocs')}
              onclick={() => openUrl(streamKeyDocs[platform].url)}
            />
          </HelpPopover>
        </span>
        <span class="sub">{destination?.name || t('dest.notConnected')}</span>
        {#if accounts.failed === platform}
          <span class="failed">{t('dest.connectFailed')}</span>
        {/if}
        {#if !destination && accounts.oauth.includes(platform)}
          <button class="link" onclick={() => (editing = blank(platform))}>
            {t('dest.useKey')}
          </button>
        {/if}
      </span>
      {#if destination}
        {#if keyOnly(platform)}
          <Button variant="primary" onclick={() => connect(platform)}>
            <Icon icon={Link2} />{t('dest.connectRow')}
          </Button>
        {/if}
        <Button onclick={() => disconnect(platform)}>
          <Icon icon={LogOut} />{t('dest.disconnect')}
        </Button>
      {:else}
        <Button variant="primary" onclick={() => connect(platform)}>
          <Icon icon={Link2} />{t('dest.connectRow')}
        </Button>
      {/if}
    </div>
    {#if editing?.platform === platform}{@render form(editing)}{/if}
  </div>
{/each}
<UpcomingList />

<h3 class="section"><Icon icon={Server} size={14} />{t('dest.custom')}</h3>
{#each custom as destination (destination.id)}
  <div class="card">
    <div class="row">
      <span class="tile"><PlatformLogo platform="custom" /></span>
      <span class="text">
        <span class="name">{transportNames[transportOf(destination)]} · {destination.name}</span>
        <span class="url">{destination.server}</span>
      </span>
      <Button onclick={() => (editing = destination)}>
        <Icon icon={Pencil} />{t('dest.edit')}
      </Button>
      <IconButton
        icon={Trash2}
        label={t('dest.remove')}
        tone="danger"
        onclick={() => remove(destination.id)}
      />
    </div>
    {#if editing?.id === destination.id}{@render form(editing)}{/if}
  </div>
{/each}
{#if editing?.platform === 'custom' && !custom.some((d) => d.id === editing?.id)}
  <div class="card">{@render form(editing)}</div>
{:else}
  <div>
    <Button variant="ghost" onclick={() => (editing = blank('custom'))}>
      <Icon icon={Plus} />{t('dest.add')}
    </Button>
  </div>
{/if}

<style>
  .section {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    margin: var(--space-lg) 0 var(--space-sm);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .card {
    margin-bottom: var(--space-sm);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    min-height: 64px;
    padding: 0 14px;
  }

  .tile {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: var(--radius-sm);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .name {
    font: var(--text-body-strong);
  }

  .url {
    overflow: hidden;
    color: var(--color-text-secondary);
    font: var(--text-mono-small);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .platform {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  .sub {
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .failed {
    color: var(--color-warning-default);
    font: var(--text-label);
  }

  .link {
    align-self: flex-start;
    padding: 0;
    border: none;
    background: none;
    color: var(--color-accent-default);
    font: var(--text-label);
    cursor: pointer;
  }
</style>
