<script lang="ts">
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import OutputDeviceSelect from '$src/shared/audio/OutputDeviceSelect.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { FilterKind } from '$src/shared/bindings/FilterKind';
  import type { SourceId } from '$src/shared/bindings/SourceId';
  import { setups } from '../../setups/setupStore.svelte';
  import { hasAudio } from '../../mixer/hasAudio';
  import { nvidiaAudio } from './nvidiaAudio.svelte';
  import { detectors, expanderPreset, expanderPresets, suppressionMethods } from './filterChoices';

  interface Props {
    kind: FilterKind;
    onedit: (change: Partial<FilterKind>) => void;
  }

  let { kind, onedit }: Props = $props();
  const NONE = '';
  const methods = $derived(
    labelledOptions(suppressionMethods).filter(
      (m) => m.value !== 'nvidia' || nvidiaAudio.available,
    ),
  );
  const sidechains = $derived([
    { value: NONE, label: t('filters.sidechain.none') },
    ...(setups.active?.scenes.sources ?? [])
      .filter((s) => hasAudio(s.kind, s.id))
      .map((s) => ({ value: s.id, label: s.name })),
  ]);
</script>

{#if kind.type === 'expander'}
  <FormRow label={t('filters.preset')}>
    <Select
      value={kind.preset}
      label={t('filters.preset')}
      options={labelledOptions(expanderPresets)}
      onchange={(preset) => onedit(expanderPreset(preset))}
    />
  </FormRow>
{/if}
{#if kind.type === 'expander' || kind.type === 'upwardCompressor'}
  <FormRow label={t('filters.detector')}>
    <Select
      value={kind.detector}
      label={t('filters.detector')}
      options={labelledOptions(detectors)}
      onchange={(detector) => onedit({ detector })}
    />
  </FormRow>
{:else if kind.type === 'noiseSuppression'}
  <FormRow label={t('filters.method')}>
    <Select
      value={kind.method}
      label={t('filters.method')}
      options={methods}
      onchange={(method) => onedit({ method })}
    />
  </FormRow>
{:else if kind.type === 'compressor'}
  <FormRow label={t('filters.sidechain')}>
    <Select
      value={kind.sidechain ?? NONE}
      label={t('filters.sidechain')}
      options={sidechains}
      onchange={(id: SourceId) => onedit({ sidechain: id === NONE ? null : id })}
    />
  </FormRow>
{:else if kind.type === 'monitor'}
  <FormRow label={t('filters.device')}>
    <OutputDeviceSelect
      value={kind.device}
      label={t('filters.device')}
      onchange={(device) => onedit({ device })}
    />
  </FormRow>
{/if}
