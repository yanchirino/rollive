<script lang="ts">
  import ColorField from '$src/shared/ui/ColorField.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { opacityOf, withOpacity } from '$src/shared/color/packedColor';
  import type { ChatOverlaySettings } from '$src/shared/bindings/ChatOverlaySettings';
  import type { Platform } from '$src/shared/bindings/Platform';
  import PlatformLogo from '../../streaming/PlatformLogo.svelte';
  import { platformNames } from '../../streaming/platforms';
  import BrowserUnavailable from '../browser/BrowserUnavailable.svelte';
  import { CHAT_OVERLAY_DEFAULTS } from './CONTENT_SOURCE_DEFAULTS';
  import { CONTENT_SOURCE_RANGES } from './CONTENT_SOURCE_RANGES';
  import FontFields from './FontFields.svelte';
  import { overlayStyles } from './overlayStyles';

  interface Props {
    chat: ChatOverlaySettings;
  }

  let { chat = $bindable() }: Props = $props();

  function toggle(platform: Platform) {
    chat.platforms = chat.platforms.includes(platform)
      ? chat.platforms.filter((p) => p !== platform)
      : CHAT_OVERLAY_DEFAULTS.platforms.filter((p) => p === platform || chat.platforms.includes(p));
  }
</script>

<BrowserUnavailable />
<FormRow label={t('add.size')}>
  <NumberField
    bind:value={chat.width}
    label={t('add.widthField')}
    suffix={t('units.px')}
    compact
    {...CONTENT_SOURCE_RANGES.overlaySize}
  />
  <NumberField
    bind:value={chat.height}
    label={t('add.heightField')}
    suffix={t('units.px')}
    compact
    {...CONTENT_SOURCE_RANGES.overlaySize}
  />
</FormRow>
<FormRow label={t('overlay.style')}>
  <Select
    bind:value={chat.style}
    label={t('overlay.style')}
    options={labelledOptions(overlayStyles)}
  />
</FormRow>
<FormRow label={t('overlay.platforms')}>
  <div class="chips" role="group" aria-label={t('overlay.platforms')}>
    {#each CHAT_OVERLAY_DEFAULTS.platforms as platform (platform)}
      <button
        type="button"
        class="chip"
        aria-pressed={chat.platforms.includes(platform)}
        onclick={() => toggle(platform)}
      >
        <PlatformLogo {platform} size={12} />{platformNames[platform]}
      </button>
    {/each}
  </div>
</FormRow>
<FormRow label={t('overlay.lines')}>
  <NumberField
    bind:value={chat.maxLines}
    label={t('overlay.lines')}
    {...CONTENT_SOURCE_RANGES.chatLines}
  />
</FormRow>
<FormRow label={t('overlay.fade')}>
  <NumberField
    bind:value={chat.fadeS}
    label={t('overlay.fade')}
    suffix={t('units.s')}
    {...CONTENT_SOURCE_RANGES.chatFadeS}
  />
</FormRow>
<FormRow label={t('overlay.background')}>
  <ColorField
    value={chat.background}
    label={t('overlay.background')}
    onchange={(color) => (chat.background = withOpacity(color, opacityOf(chat.background)))}
  />
  <NumberField
    value={opacityOf(chat.background)}
    label={t('overlay.opacity')}
    suffix={t('units.percent')}
    compact
    onchange={(percent) => (chat.background = withOpacity(chat.background, percent))}
    {...CONTENT_SOURCE_RANGES.opacity}
  />
</FormRow>
<FontFields bind:font={chat.font} />

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 var(--space-sm);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-full);
    background: none;
    color: var(--color-text-tertiary);
    font: var(--text-label);
    cursor: pointer;
  }

  .chip[aria-pressed='true'] {
    border-color: var(--color-border-default);
    color: var(--color-text-primary);
  }
</style>
