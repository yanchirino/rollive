<script lang="ts">
  import { Eye, Link2, Plus, Tag, TriangleAlert } from '@lucide/svelte';
  import Pill from '$src/shared/ui/Pill.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Destination } from '$src/shared/bindings/Destination';
  import type { Platform } from '$src/shared/bindings/Platform';
  import type { PlatformCategory } from '$src/shared/bindings/PlatformCategory';
  import type { Privacy } from '$src/shared/bindings/Privacy';
  import type { YoutubeOptions } from '$src/shared/bindings/YoutubeOptions';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { formatBytes } from '$src/shared/format/formatBytes';
  import { accountOf as chatAccount, loadAccounts } from '../chat/chatStore.svelte';
  import { SettingsSection } from '../settings/SettingsSection';
  import {
    setBroadcast,
    setDestinations,
    setVerticalDestinations,
  } from '../setups/setupStore.svelte';
  import { canvasFormats } from '../studio/canvasFormats';
  import { StudioCanvas } from '../studio/StudioCanvas';
  import { openSettings } from '../studio/studioStore.svelte';
  import { accounts, connectAccount } from './accountStore.svelte';
  import {
    applyBroadcast,
    broadcast,
    failureOf,
    goLive,
    liveOf,
    sendThumbnail,
  } from './broadcastStore.svelte';
  import LinkDot from './LinkDot.svelte';
  import PlatformLogo from './PlatformLogo.svelte';
  import PlatformOptions from './PlatformOptions.svelte';
  import { platformNames, platforms, TITLE_MAX } from './platforms';
  import UpcomingList from './UpcomingList.svelte';
  import LiveInfo from './LiveInfo.svelte';
  import LiveWatch from './LiveWatch.svelte';
  import YoutubeHealth from './YoutubeHealth.svelte';
  import YoutubeIssues from './YoutubeIssues.svelte';
  import { linkOf, streaming } from './streamingStore.svelte';

  interface Props {
    setup: Setup;
    all: Destination[];
  }

  let { setup, all }: Props = $props();
  let title = $derived(setup.broadcast.title);
  const custom = $derived(all.filter((d) => d.platform === 'custom'));
  const isOn = (d: Destination) => setup.destinations.includes(d.id);
  const isWhip = (d: Destination) => d.platform === 'custom' && d.protocol === 'whip';
  // Opus is only encoded when the stream started with a WHIP destination.
  const hasOpus = $derived(all.some((d) => isOn(d) && isWhip(d)));
  const missesCanvas = (d: Destination) =>
    !isOn(d) && !setup.scenes.vertical && streaming.vertical.includes(d.id);
  const blocked = (d: Destination) =>
    missesCanvas(d) || (streaming.active && isWhip(d) && !isOn(d) && !hasOpus);
  const signedIn = (platform: Platform) => chatAccount(platform) !== undefined;
  // Title and category only reach platforms Rollive is signed in to.
  const editable = $derived(all.some((d) => isOn(d) && signedIn(d.platform)));
  const accountOf = (d: Destination) => (signedIn(d.platform) ? d.name : d.channel);
  const youtubeLive = $derived(
    streaming.active && all.some((d) => d.platform === 'youtube' && isOn(d) && signedIn('youtube')),
  );
  const youtube = $derived(youtubeLive ? liveOf('youtube') : undefined);

  function setOn(d: Destination, on: boolean) {
    return setDestinations((current) => {
      const others = current.filter((id) => id !== d.id);
      return on ? [...others, d.id] : others;
    });
  }

  const canvases = $derived(
    [StudioCanvas.Main, StudioCanvas.Vertical].map((canvas) => {
      const { label, icon } = canvasFormats[canvas];
      return { value: canvas, label: t(label), icon };
    }),
  );
  const hasVertical = $derived(Boolean(setup.scenes.vertical));
  const isVertical = (d: Destination) =>
    linkOf(d.id)?.vertical ?? (hasVertical && setup.verticalDestinations?.includes(d.id));
  const canvasOf = (d: Destination) => (isVertical(d) ? StudioCanvas.Vertical : StudioCanvas.Main);

  function setCanvas(d: Destination, canvas: StudioCanvas) {
    return setVerticalDestinations((current) => {
      const others = current.filter((id) => id !== d.id);
      return canvas === StudioCanvas.Vertical ? [...others, d.id] : others;
    });
  }

  async function connect(platform: Platform) {
    if (!accounts.oauth.includes(platform)) {
      openSettings(SettingsSection.Accounts, platform);
      return;
    }
    const destination = await connectAccount(platform);
    await loadAccounts();
    if (destination && !isOn(destination)) await setOn(destination, true);
  }

  async function setYoutube(patch: Partial<YoutubeOptions>) {
    await setBroadcast((current) => ({
      ...current,
      youtube: { ...current.youtube, ...patch },
    }));
    if (patch.thumbnail && streaming.active) await sendThumbnail();
  }

  const categoryOf = (platform: Platform) =>
    setup.broadcast.categories.find((c) => c.platform === platform);

  function setCategory(platform: Platform, category: PlatformCategory | undefined) {
    return setBroadcast((current) => {
      const others = current.categories.filter((c) => c.platform !== platform);
      return { ...current, categories: category ? [...others, category] : others };
    });
  }
</script>

{#snippet live(destination: Destination)}
  {@const link = linkOf(destination.id)}
  {@const failure = failureOf(destination.platform)}
  {#if failure?.reason === 'quotaExceeded'}
    <Tooltip text={t('dest.quotaReset')}>
      <span class="warning quota">
        <Icon icon={TriangleAlert} size={12} />{t('dest.quotaExceeded')}
      </span>
    </Tooltip>
  {:else if failure}
    <Tooltip text={t('dest.applyFailed', { name: platformNames[destination.platform] })}>
      <span class="warning"><Icon icon={TriangleAlert} size={12} /></span>
    </Tooltip>
  {/if}
  {#if link}
    <span class="meta">
      <LinkDot state={link.state} />
      <span class="mono">{formatBytes(link.bytesSent)}</span>
    </span>
  {/if}
{/snippet}

{#snippet toggle(destination: Destination)}
  {#snippet control()}
    <Toggle
      checked={isOn(destination)}
      label={t('dest.onAir', { name: destination.name })}
      disabled={blocked(destination)}
      onchange={(on) => setOn(destination, on)}
    />
  {/snippet}
  {#if missesCanvas(destination)}
    <Tooltip text={t('dest.missesCanvas')}>{@render control()}</Tooltip>
  {:else}
    {@render control()}
  {/if}
{/snippet}

{#snippet canvasPicker(destination: Destination)}
  {#snippet picker()}
    <Segmented
      options={canvases}
      value={canvasOf(destination)}
      label={t('dest.canvas', { name: destination.name })}
      disabled={!hasVertical || streaming.active}
      onchange={(canvas) => setCanvas(destination, canvas)}
    />
  {/snippet}
  <div class="canvas">
    <span class="format">{t('dest.format')}</span>
    {#if hasVertical || streaming.active}
      {@render picker()}
    {:else}
      <Tooltip text={t('dest.format.off')}>{@render picker()}</Tooltip>
    {/if}
  </div>
{/snippet}

{#if streaming.active}<LiveWatch />{/if}

<div class="panel">
  {#if editable}
    <div class="title">
      <span class="caption">
        <span>{t('dest.title')}</span>
        <span>{title.length} / {TITLE_MAX}</span>
      </span>
      <Field
        bind:value={title}
        label={t('dest.title')}
        placeholder={t('dest.title')}
        maxlength={TITLE_MAX}
        onchange={() => setBroadcast((current) => ({ ...current, title }))}
      />
    </div>
  {/if}
  <ul class="list">
    {#each platforms as platform (platform)}
      {@const destination = all.find((d) => d.platform === platform)}
      {@const account = destination && accountOf(destination)}
      {@const category = categoryOf(platform)}
      <li class="row" class:muted={!destination}>
        <div class="head">
          <PlatformLogo {platform} />
          <span class="name">
            {platformNames[platform]}{#if account}&nbsp;· {account}{/if}
          </span>
          {#if destination}
            {@render toggle(destination)}
            {#if signedIn(platform)}
              <PlatformOptions
                {platform}
                account={destination.name}
                {category}
                privacy={setup.broadcast.privacy}
                youtube={setup.broadcast.youtube}
                locked={streaming.active}
                oncategory={(next) => setCategory(platform, next)}
                onprivacy={(privacy: Privacy) =>
                  setBroadcast((current) => ({ ...current, privacy }))}
                onyoutube={setYoutube}
              />
            {/if}
          {:else}
            <Button variant="primary" onclick={() => connect(platform)}>
              <Icon icon={Link2} />{t('dest.connectRow')}
            </Button>
          {/if}
        </div>
        {#if destination}{@render canvasPicker(destination)}{/if}
        {#if accounts.failed === platform}
          <span class="failed">{t('dest.connectFailed')}</span>
        {/if}
        {#if destination && (signedIn(platform) || linkOf(destination.id))}
          {@const status = streaming.active && isOn(destination) ? liveOf(platform) : undefined}
          {#if status}
            <div class="meta-row"><LiveInfo {status} /></div>
          {/if}
          {#if linkOf(destination.id) || failureOf(platform) || (platform === 'youtube' && youtube?.health)}
            <div class="meta-row">
              {@render live(destination)}
              {#if platform === 'youtube' && youtube?.health}
                <YoutubeHealth health={youtube.health} />
              {/if}
            </div>
          {/if}
          {#if category || platform === 'youtube'}
            <div class="meta-row">
              {#if category}<Pill icon={Tag}>{category.name}</Pill>{/if}
              {#if platform === 'youtube'}
                <Pill icon={Eye}>{t(`dest.privacy.${setup.broadcast.privacy}`)}</Pill>
              {/if}
            </div>
          {/if}
        {/if}
        {#if platform === 'youtube' && youtube}
          {#if youtube.stage === 'preview'}
            <Button variant="live" disabled={broadcast.goingLive} onclick={goLive}>
              {t(broadcast.goingLive ? 'yt.goingLive' : 'yt.goLive')}
            </Button>
          {/if}
          <YoutubeIssues issues={youtube.issues} />
        {/if}
      </li>
    {/each}
    <li><UpcomingList /></li>
    {#each custom as destination (destination.id)}
      <li class="row">
        <div class="head">
          <PlatformLogo platform="custom" />
          <span class="name">{destination.name}</span>
          {@render toggle(destination)}
        </div>
        {@render canvasPicker(destination)}
        {#if linkOf(destination.id)}
          <div class="meta-row">{@render live(destination)}</div>
        {/if}
      </li>
    {/each}
  </ul>
  {#if streaming.active}
    {#if editable}
      <div class="apply">
        <Button variant="primary" onclick={applyBroadcast}>{t('dest.applyLive')}</Button>
      </div>
    {/if}
  {:else}
    <div>
      <Button variant="ghost" onclick={() => openSettings(SettingsSection.Accounts)}>
        <Icon icon={Plus} />{t('dest.addCustom')}
      </Button>
    </div>
  {/if}
</div>

<style>
  .panel {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow-y: auto;
    gap: var(--space-md);
    padding: var(--space-lg);
  }

  /* The panel scrolls, so applying stays reachable below a long destination list. */
  .apply {
    display: flex;
    flex-direction: column;
    position: sticky;
    bottom: 0;
    margin-bottom: calc(var(--space-lg) * -1);
    padding: var(--space-md) 0 var(--space-lg);
    background: var(--color-bg-surface);
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-md);
  }

  .muted .head > :global(:not(button)) {
    opacity: 0.5;
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font: var(--text-body-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
  }

  .caption {
    display: flex;
    justify-content: space-between;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .canvas {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-xs);
    padding-left: 28px;
  }

  .format {
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .canvas :global(.seg) {
    width: 180px;
  }

  .meta-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-sm);
    padding-left: 28px;
  }

  .meta {
    display: flex;
    flex: none;
    white-space: nowrap;
    align-items: center;
    gap: var(--space-xs);
    color: var(--color-text-tertiary);
  }

  .failed {
    padding-left: 28px;
    color: var(--color-warning-default);
    font: var(--text-label);
  }

  .warning {
    display: flex;
    color: var(--color-warning-default);
  }

  .quota {
    align-items: center;
    gap: var(--space-xs);
    font: var(--text-label);
  }

  .mono {
    font: var(--text-mono-small);
  }
</style>
