<script lang="ts">
  import Field from '$src/shared/ui/Field.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { RegionRule } from '$src/shared/bindings/RegionRule';
  import type { YoutubeOptions } from '$src/shared/bindings/YoutubeOptions';
  import { LATENCIES } from './LATENCIES';
  import { PREVIEW_DELAYS } from './PREVIEW_DELAYS';
  import ThumbnailPicker from './ThumbnailPicker.svelte';
  import { broadcast } from './broadcastStore.svelte';

  interface Props {
    options: YoutubeOptions;
    /** YouTube fixes these when the broadcast is created. */
    locked: boolean;
    onchange: (patch: Partial<YoutubeOptions>) => void;
  }

  let { options, locked, onchange }: Props = $props();
  let regions = $derived(options.regions.join(', '));
  const RULES: readonly RegionRule[] = ['blocked', 'allowed'];
  const ISO_REGION = /^[A-Z]{2}$/;

  const set = (patch: Partial<YoutubeOptions>) => onchange(patch);
  const flags = $derived([
    { key: 'dvr', label: t('yt.dvr') },
    { key: 'embed', label: t('yt.embed') },
    { key: 'recordFromStart', label: t('yt.recordFromStart') },
  ] as const);

  function saveRegions() {
    const codes = regions.split(/[\s,]+/).map((code) => code.toUpperCase());
    set({ regions: [...new Set(codes.filter((code) => ISO_REGION.test(code)))] });
  }
</script>

<fieldset class="form" disabled={locked}>
  <FormRow layout={FormRowLayout.Compact} label={t('yt.latency')}>
    <Select
      value={options.latency}
      label={t('yt.latency')}
      options={LATENCIES.map((value) => ({ value, label: t(`yt.latency.${value}`) }))}
      onchange={(latency) => set({ latency })}
    />
  </FormRow>
  {#if options.preview && options.latency === 'normal'}
    <FormRow layout={FormRowLayout.Compact} label={t('yt.delay')}>
      <Select
        value={options.delaySeconds}
        label={t('yt.delay')}
        options={PREVIEW_DELAYS.map((value) => ({
          value,
          label: value ? t('yt.delaySeconds', { value }) : t('yt.noDelay'),
        }))}
        onchange={(delaySeconds) => set({ delaySeconds })}
      />
    </FormRow>
  {/if}
  <FormRow layout={FormRowLayout.Compact} label={t('yt.preview')}>
    <Toggle
      checked={options.preview}
      label={t('yt.preview')}
      onchange={(preview) => set({ preview })}
    />
  </FormRow>
  {#each flags as flag (flag.key)}
    <FormRow layout={FormRowLayout.Compact} label={flag.label}>
      <Toggle
        checked={options[flag.key]}
        label={flag.label}
        onchange={(on) => set({ [flag.key]: on })}
      />
    </FormRow>
  {/each}
  <FormRow layout={FormRowLayout.Compact} label={t('yt.360')}>
    <Toggle
      checked={options.projection === '360'}
      label={t('yt.360')}
      onchange={(on) => set({ projection: on ? '360' : 'rectangular' })}
    />
  </FormRow>
  <span class="caption">{t('yt.regions')}</span>
  <Segmented
    value={options.regionRule}
    label={t('yt.regions')}
    options={RULES.map((value) => ({ value, label: t(`yt.regions.${value}`) }))}
    onchange={(regionRule) => set({ regionRule })}
  />
  <Field
    bind:value={regions}
    label={t('yt.regionCodes')}
    placeholder={t('yt.regionCodes')}
    onchange={saveRegions}
  />
</fieldset>
<ThumbnailPicker
  path={options.thumbnail}
  refused={broadcast.thumbnail === 'refused'}
  onchange={(thumbnail) => set({ thumbnail })}
/>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    min-width: 0;
    margin: 0;
    padding: 0;
    border: none;
  }

  .caption {
    margin-top: var(--space-xs);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }
</style>
