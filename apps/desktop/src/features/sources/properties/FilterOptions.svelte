<script lang="ts">
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import ColorField from '$src/shared/ui/ColorField.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { FilterKind } from '$src/shared/bindings/FilterKind';
  import type { MaskMode } from '$src/shared/bindings/MaskMode';
  import { filterColors } from './filterColors';
  import { togglesOf } from './filterToggles';
  import { packedKeyColor } from './keyColors';
  import { maskModes } from './maskModes';
  import {
    CUSTOM_KEY,
    chromaKeyChoices,
    colorKeyChoices,
    keyChoiceOf,
    removalModes,
    resolutionKey,
    resolutionOptions,
    samplings,
    sdrGammas,
    toneTransforms,
    type KeyChoice,
  } from './videoChoices';

  interface Props {
    kind: FilterKind;
    onedit: (change: Partial<FilterKind>) => void;
  }

  let { kind, onedit }: Props = $props();
  const values = $derived(new Map(Object.entries(kind)));
  const modes = $derived([
    { value: 'relative', label: t('filters.relative') },
    { value: 'absolute', label: t('filters.absolute') },
  ]);
  function pickKey(choice: KeyChoice, current: number) {
    onedit({ color: choice === CUSTOM_KEY ? { custom: current } : choice });
  }
</script>

{#if kind.type === 'chromaKey' || kind.type === 'colorKey'}
  <FormRow label={t('filters.keyColorType')}>
    <Select
      value={keyChoiceOf(kind.color)}
      label={t('filters.keyColorType')}
      options={labelledOptions(kind.type === 'chromaKey' ? chromaKeyChoices : colorKeyChoices)}
      onchange={(choice: KeyChoice) => pickKey(choice, packedKeyColor(kind.color))}
    />
  </FormRow>
  {#if typeof kind.color !== 'string'}
    <FormRow label={t('filters.keyColor')}>
      <ColorField
        value={kind.color.custom}
        label={t('filters.keyColor')}
        onchange={(custom) => onedit({ color: { custom } })}
      />
    </FormRow>
  {/if}
{:else if kind.type === 'cropPad'}
  <Segmented
    label={t('filters.cropMode')}
    value={kind.relative ? 'relative' : 'absolute'}
    options={modes}
    onchange={(mode: string) => onedit({ relative: mode === 'relative' })}
  />
{:else if kind.type === 'scale'}
  <FormRow label={t('filters.sampling')}>
    <Select
      value={kind.sampling}
      label={t('filters.sampling')}
      options={labelledOptions(samplings)}
      onchange={(sampling) => onedit({ sampling })}
    />
  </FormRow>
  <FormRow label={t('filters.resolution')}>
    <Select
      value={resolutionKey(kind.resolution)}
      label={t('filters.resolution')}
      options={resolutionOptions(kind.resolution).map((r) => ({
        value: resolutionKey(r),
        label:
          r.type === 'none' || r.type === 'base'
            ? t(r.type === 'none' ? 'filters.resolution.none' : 'filters.resolution.base')
            : r.type === 'aspect'
              ? `${r.width}:${r.height}`
              : `${r.width}×${r.height}`,
      }))}
      onchange={(key: string) =>
        onedit({
          resolution: resolutionOptions(kind.resolution).find((r) => resolutionKey(r) === key),
        })}
    />
  </FormRow>
{:else if kind.type === 'imageMask'}
  <FormRow label={t('filters.maskMode')}>
    <Select
      value={kind.mode}
      label={t('filters.maskMode')}
      options={labelledOptions(maskModes)}
      onchange={(mode: MaskMode) => onedit({ mode })}
    />
  </FormRow>
{:else if kind.type === 'backgroundRemoval'}
  <FormRow label={t('filters.removalMode')}>
    <Select
      value={kind.mode}
      label={t('filters.removalMode')}
      options={labelledOptions(removalModes)}
      onchange={(mode) => onedit({ mode })}
    />
  </FormRow>
{:else if kind.type === 'hdrTonemap'}
  <FormRow label={t('filters.toneTransform')}>
    <Select
      value={kind.transform}
      label={t('filters.toneTransform')}
      options={labelledOptions(toneTransforms)}
      onchange={(transform) => onedit({ transform })}
    />
  </FormRow>
{:else if kind.type === 'sdrOnHdr'}
  <FormRow label={t('filters.gamma')}>
    <Select
      value={kind.gamma}
      label={t('filters.gamma')}
      options={labelledOptions(sdrGammas)}
      onchange={(gamma) => onedit({ gamma })}
    />
  </FormRow>
{/if}
{#each filterColors[kind.type] ?? [] as color (color.key)}
  <FormRow label={t(color.label)}>
    <ColorField
      value={Number(values.get(color.key))}
      label={t(color.label)}
      onchange={(packed) => onedit({ [color.key]: packed })}
    />
  </FormRow>
{/each}
{#each togglesOf(kind) as toggle (toggle.key)}
  <FormRow label={t(toggle.label)}>
    <Toggle
      checked={values.get(toggle.key) === true}
      label={t(toggle.label)}
      onchange={(on) => onedit({ [toggle.key]: on })}
    />
  </FormRow>
{/each}
