<script lang="ts">
  import { EllipsisVertical } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import { clickOutside } from '$src/shared/ui/clickOutside';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Platform } from '$src/shared/bindings/Platform';
  import type { PlatformCategory } from '$src/shared/bindings/PlatformCategory';
  import type { Privacy } from '$src/shared/bindings/Privacy';
  import type { YoutubeOptions } from '$src/shared/bindings/YoutubeOptions';
  import CategoryPicker from './CategoryPicker.svelte';
  import PlatformLogo from './PlatformLogo.svelte';
  import { PRIVACIES } from './PRIVACIES';
  import { platformNames } from './platforms';
  import YoutubeOptionsForm from './YoutubeOptionsForm.svelte';

  interface Props {
    platform: Platform;
    account: string;
    category: PlatformCategory | undefined;
    privacy: Privacy;
    youtube: YoutubeOptions;
    /** Visibility and YouTube options only apply before the broadcast exists. */
    locked: boolean;
    oncategory: (category: PlatformCategory | undefined) => void;
    onprivacy: (privacy: Privacy) => void;
    onyoutube: (patch: Partial<YoutubeOptions>) => void;
  }

  let {
    platform,
    account,
    category,
    privacy,
    youtube,
    locked,
    oncategory,
    onprivacy,
    onyoutube,
  }: Props = $props();
  let open = $state(false);
  const name = $derived(platformNames[platform]);
  const privacyOptions = $derived(
    PRIVACIES.map((value) => ({ value, label: t(`dest.privacy.${value}`) })),
  );

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') open = false;
  }
</script>

<svelte:window {onkeydown} />

<div class="options" use:clickOutside={() => (open = false)}>
  <button
    class="trigger"
    aria-label={t('dest.options', { name })}
    aria-haspopup="dialog"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <Icon icon={EllipsisVertical} size={14} />
  </button>
  {#if open}
    <div class="popover" role="dialog" aria-label={t('dest.options', { name })}>
      <span class="head"><PlatformLogo {platform} size={16} />{name} · {account}</span>
      <span class="caption">{t('dest.categoryLabel')}</span>
      <CategoryPicker {platform} value={category} onchange={oncategory} />
      {#if platform === 'youtube'}
        <span class="caption">{t('dest.privacy')}</span>
        {#if locked}
          <span class="locked">{t(`dest.privacy.${privacy}`)}</span>
        {:else}
          <Segmented
            value={privacy}
            label={t('dest.privacy')}
            options={privacyOptions}
            onchange={onprivacy}
          />
        {/if}
        <YoutubeOptionsForm options={youtube} {locked} onchange={onyoutube} />
      {/if}
    </div>
  {/if}
</div>

<style>
  .options {
    position: relative;
  }

  .trigger {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-tertiary);
    cursor: pointer;
  }

  .trigger:hover,
  .trigger[aria-expanded='true'] {
    background: var(--color-bg-hover);
    color: var(--color-text-primary);
  }

  .popover {
    position: absolute;
    top: calc(100% + var(--space-xs));
    right: 0;
    z-index: 20;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    width: 296px;
    max-height: 70vh;
    overflow-y: auto;
    scrollbar-gutter: stable;
    padding: var(--space-md);
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    box-shadow: var(--shadow-popover);
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    font: var(--text-body-strong);
  }

  .caption {
    margin-top: var(--space-xs);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .locked {
    color: var(--color-text-secondary);
    font: var(--text-label);
  }
</style>
