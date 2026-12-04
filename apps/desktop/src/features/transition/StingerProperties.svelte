<script lang="ts">
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { TrackMatte } from '$src/shared/bindings/TrackMatte';
  import type { TransitionPoint } from '$src/shared/bindings/TransitionPoint';
  import { monitoringOptions } from '../mixer/advanced/monitoringOptions';
  import { AUDIO_FADE_STYLES } from './AUDIO_FADE_STYLES';
  import FileField from './FileField.svelte';
  import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
  import type { Kind } from '$src/shared/types/Kind';
  import { MATTE_LAYOUTS } from './MATTE_LAYOUTS';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { STINGER_EXTENSIONS } from './stingerExtensions';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';

  interface Props {
    kind: Kind<TransitionKind, 'stinger'>;
    missing: boolean;
    onchange: (kind: Kind<TransitionKind, 'stinger'>) => void;
  }

  const POINT_MAX = 120_000;
  const NEW_MATTE: TrackMatte = { layout: 'horizontal', path: '', invert: false };

  let { kind, missing, onchange }: Props = $props();
  const units = $derived([
    { value: 'ms' as const, label: t('transition.pointMs') },
    { value: 'frame' as const, label: t('transition.pointFrames') },
  ]);
  const monitoring = $derived(monitoringOptions.map((o) => ({ ...o, label: t(o.label) })));

  function setPoint(point: TransitionPoint) {
    onchange({ ...kind, point });
  }

  function setMatte(change: Partial<TrackMatte>) {
    if (kind.matte) onchange({ ...kind, matte: { ...kind.matte, ...change } });
  }
</script>

<FormRow layout={FormRowLayout.Property} label={t('transition.videoFile')}>
  <FileField
    path={kind.path}
    label={t('transition.videoFile')}
    extensions={STINGER_EXTENSIONS}
    {missing}
    onchange={(path) => onchange({ ...kind, path })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.point')}>
  <Segmented
    options={units}
    value={kind.point.unit}
    label={t('transition.point')}
    onchange={(unit) => setPoint({ unit, value: kind.point.value })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.pointValue')}>
  <NumberField
    value={kind.point.value}
    label={t('transition.pointValue')}
    min={0}
    max={POINT_MAX}
    suffix={kind.point.unit === 'ms' ? t('units.ms') : undefined}
    onchange={(value) => setPoint({ unit: kind.point.unit, value })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.hwDecode')}>
  <Toggle
    checked={kind.hwDecode}
    label={t('transition.hwDecode')}
    onchange={(hwDecode) => onchange({ ...kind, hwDecode })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.preload')}>
  <Toggle
    checked={kind.preload}
    label={t('transition.preload')}
    onchange={(preload) => onchange({ ...kind, preload })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.trackMatte')}>
  <Toggle
    checked={kind.matte !== null}
    label={t('transition.trackMatte')}
    onchange={(on) => onchange({ ...kind, matte: on ? NEW_MATTE : null })}
  />
</FormRow>
{#if kind.matte}
  <FormRow layout={FormRowLayout.Property} label={t('transition.matteLayout')}>
    <Select
      value={kind.matte.layout}
      label={t('transition.matteLayout')}
      options={labelledOptions(MATTE_LAYOUTS)}
      onchange={(layout) => setMatte({ layout })}
    />
  </FormRow>
  {#if kind.matte.layout === 'separateFile'}
    <FormRow layout={FormRowLayout.Property} label={t('transition.matteFile')}>
      <FileField
        path={kind.matte.path}
        label={t('transition.matteFile')}
        extensions={STINGER_EXTENSIONS}
        onchange={(path) => setMatte({ path })}
      />
    </FormRow>
  {/if}
  <FormRow layout={FormRowLayout.Property} label={t('transition.invertMatte')}>
    <Toggle
      checked={kind.matte.invert}
      label={t('transition.invertMatte')}
      onchange={(invert) => setMatte({ invert })}
    />
  </FormRow>
{/if}
<FormRow layout={FormRowLayout.Property} label={t('transition.audioFade')}>
  <Select
    value={kind.audioFade}
    label={t('transition.audioFade')}
    options={labelledOptions(AUDIO_FADE_STYLES)}
    onchange={(audioFade) => onchange({ ...kind, audioFade })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.monitoring')}>
  <Select
    value={kind.monitoring}
    label={t('transition.monitoring')}
    options={monitoring}
    onchange={(value) => onchange({ ...kind, monitoring: value })}
  />
</FormRow>
