<script lang="ts">
  import ColorField from '$src/shared/ui/ColorField.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { SourceConfig } from './SourceConfig';
  import type { SourceTypeId } from './SourceTypeId';
  import type { DeviceOption } from './DeviceOption';
  import { devicesFor } from './devices';
  import CameraFormatField from './CameraFormatField.svelte';
  import ScreenCaptureFields from './ScreenCaptureFields.svelte';
  import AudioChannelFields from './AudioChannelFields.svelte';
  import BrowserFields from './BrowserFields.svelte';
  import ChatOverlayFields from './ChatOverlayFields.svelte';
  import FeaturedFields from './FeaturedFields.svelte';
  import ImageFields from './ImageFields.svelte';
  import MediaFields from './MediaFields.svelte';
  import SlideshowFields from './SlideshowFields.svelte';
  import TextFields from './TextFields.svelte';
  import { COLOR_SIZE } from './COLOR_SOURCE_DEFAULTS';
  import { guestSlots } from '../../guests/guestSlots';
  import ExtensionFields from '../../extensions/ExtensionFields.svelte';
  import { findExtension } from '../../extensions/extensionsStore.svelte';

  interface Props {
    type: SourceTypeId;
    config: SourceConfig;
    scenes: readonly Scene[];
  }

  let { type, config = $bindable(), scenes }: Props = $props();
  let devices = $state<DeviceOption[]>([]);

  const DEVICE_TYPES: readonly SourceTypeId[] = ['camera', 'audioInput', 'audioDeviceOutput'];
  const SCREEN_TYPES: readonly SourceTypeId[] = ['display', 'window'];

  // Keeps a saved choice that is still connected; otherwise falls back to the first entry.
  $effect(() => {
    void devicesFor(type).then((list) => {
      devices = list;
      const first = list[0]?.value ?? '';
      const known = (value: string) => list.some((d) => d.value === value);
      if (type === 'appAudio') {
        if (!known(config.app)) config.app = first;
      } else if (!DEVICE_TYPES.includes(type) && !known(config.deviceId)) {
        config.deviceId = first;
      } else if (config.deviceId !== '' && !known(config.deviceId)) {
        config.deviceId = '';
      }
    });
  });

  const deviceLabel = $derived(t('add.device'));
  const manifest = $derived(findExtension(config.extension.extension));
</script>

<div class="form">
  {#if SCREEN_TYPES.includes(type)}
    <ScreenCaptureFields bind:config />
  {:else if DEVICE_TYPES.includes(type)}
    <FormRow label={deviceLabel}>
      <Select
        bind:value={config.deviceId}
        label={deviceLabel}
        options={[{ value: '', label: t('add.default') }, ...devices]}
      />
    </FormRow>
    {#if type === 'camera'}
      <CameraFormatField deviceId={config.deviceId} bind:format={config.cameraFormat} />
      <FormRow label={t('add.buffering')}>
        <Toggle bind:checked={config.buffering} label={t('add.buffering')} />
      </FormRow>
    {:else}
      <AudioChannelFields bind:config output={type === 'audioDeviceOutput'} />
    {/if}
  {:else if type === 'appAudio'}
    <FormRow label={t('add.app')}>
      <Select bind:value={config.app} label={t('add.app')} options={devices} />
    </FormRow>
  {:else if type === 'image'}
    <ImageFields bind:image={config.image} />
  {:else if type === 'media'}
    <MediaFields bind:media={config.media} />
  {:else if type === 'slideshow'}
    <SlideshowFields bind:slideshow={config.slideshow} />
  {:else if type === 'text'}
    <TextFields bind:text={config.textSource} />
  {:else if type === 'color'}
    {#each [{ key: 'width', label: t('add.widthField') }, { key: 'height', label: t('add.heightField') }] as const as side (side.key)}
      <FormRow label={side.label}>
        <NumberField
          bind:value={config[side.key]}
          label={side.label}
          min={COLOR_SIZE.min}
          max={COLOR_SIZE.max}
          compact
        />
      </FormRow>
    {/each}
  {:else if type === 'browser'}
    <BrowserFields bind:browser={config.browser} />
  {:else if type === 'chat'}
    <ChatOverlayFields bind:chat={config.chatOverlay} />
  {:else if type === 'featuredMessage'}
    <FeaturedFields bind:featured={config.featured} />
  {:else if type === 'scene'}
    <FormRow label={t('add.sceneField')}>
      <Select
        bind:value={config.scene}
        label={t('add.sceneField')}
        options={scenes.map((s) => ({ value: s.id, label: s.name }))}
      />
    </FormRow>
  {:else if type === 'remoteGuest'}
    <FormRow label={t('add.slot')}>
      <Select bind:value={config.slot} label={t('add.slot')} options={guestSlots()} />
    </FormRow>
  {:else if type === 'extension' && manifest}
    <ExtensionFields
      {manifest}
      properties={config.extension.properties}
      onchange={(properties) => (config.extension = { ...config.extension, properties })}
    />
  {/if}
  {#if type === 'color'}
    <FormRow label={t('add.colorField')}>
      <ColorField bind:value={config.rgba} label={t('add.colorField')} />
    </FormRow>
  {/if}
</div>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
  }
</style>
