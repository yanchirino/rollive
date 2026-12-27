<script lang="ts">
  import {
    ArrowDown,
    ArrowUp,
    Clapperboard,
    Equal,
    Film,
    Frame,
    Hash,
    Monitor,
    MonitorUp,
    Scaling,
  } from '@lucide/svelte';
  import { operate } from '$src/shared/ipc/operate';
  import SectionTitle from '$src/shared/ui/SectionTitle.svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import SettingGroups from '../SettingGroups.svelte';
  import { onMount } from 'svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { formatNumber } from '$src/shared/format/formatNumber';
  import type { FrameRate } from '$src/shared/bindings/FrameRate';
  import type { SettingsDraft } from '../SettingsDraft';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import ResolutionField from './ResolutionField.svelte';
  import { FpsMode } from './FpsMode';
  import { fpsModeOf } from './fpsModeOf';
  import { frameRate } from './frameRate';
  import { SCALE_FILTERS } from './scaleFilters';

  interface Props {
    draft: SettingsDraft;
  }

  let { draft = $bindable() }: Props = $props();
  const MAX_INTEGER_FPS = 120;
  const MAX_FRACTION_TERM = 1_000_000;
  const SEPARATOR = '/';
  const RATE_DIGITS = 2;
  let common = $state<FrameRate[]>([]);
  let mode = $state<FpsMode>(FpsMode.Common);
  const key = (rate: FrameRate) => `${rate.num}${SEPARATOR}${rate.den}`;
  const current = $derived(key(draft.video.frameRate));
  const fps = (rate: FrameRate) =>
    t('video.fpsValue', {
      fps: formatNumber(frameRate(rate), RATE_DIGITS),
    });

  onMount(() => {
    void operate('common_frame_rates', {}).then((rates) => {
      common = rates;
      mode = fpsModeOf(draft.video.frameRate, rates);
    });
  });

  function setRate(rate: FrameRate) {
    draft.video.frameRate = { num: rate.num, den: rate.den };
  }

  function setMode(next: FpsMode) {
    mode = next;
    const nearest = Math.max(1, Math.round(frameRate(draft.video.frameRate)));
    if (next === FpsMode.Integer) setRate({ num: Math.min(nearest, MAX_INTEGER_FPS), den: 1 });
    if (next === FpsMode.Common && !common.some((rate) => key(rate) === current)) {
      const first = common[0];
      if (first) setRate(first);
    }
  }
</script>

<SectionTitle text={t('settings.video')} />
<SettingGroups>
  <SettingGroup icon={Frame} title={t('video.canvas')}>
    <FormRow layout={FormRowLayout.Setting} icon={Monitor} label={t('video.base')}>
      <ResolutionField
        bind:width={draft.video.baseWidth}
        bind:height={draft.video.baseHeight}
        label={t('video.base')}
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={MonitorUp} label={t('video.output')}>
      <ResolutionField
        bind:width={draft.video.outputWidth}
        bind:height={draft.video.outputHeight}
        label={t('video.output')}
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={Scaling} label={t('video.scaleFilter')}>
      <Select
        bind:value={draft.video.scaleFilter}
        label={t('video.scaleFilter')}
        options={labelledOptions(SCALE_FILTERS)}
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={Film} label={t('video.fps')}>
      <Segmented
        value={mode}
        label={t('video.fps')}
        options={[
          { value: FpsMode.Common, label: t('video.fpsCommon') },
          { value: FpsMode.Integer, label: t('video.fpsInteger') },
          { value: FpsMode.Fraction, label: t('video.fpsFraction') },
        ]}
        onchange={setMode}
      />
    </FormRow>
    {#if mode === FpsMode.Common}
      <FormRow layout={FormRowLayout.Setting} icon={Clapperboard} label={t('video.fpsCommon')}>
        <Select
          value={current}
          label={t('video.fpsCommon')}
          options={common.map((rate) => ({ value: key(rate), label: fps(rate) }))}
          onchange={(value) => {
            const rate = common.find((r) => key(r) === value);
            if (rate) setRate(rate);
          }}
        />
      </FormRow>
    {:else if mode === FpsMode.Integer}
      <FormRow layout={FormRowLayout.Setting} icon={Hash} label={t('video.fpsInteger')}>
        <NumberField
          bind:value={draft.video.frameRate.num}
          label={t('video.fpsInteger')}
          min={1}
          max={MAX_INTEGER_FPS}
        />
      </FormRow>
    {:else}
      <FormRow layout={FormRowLayout.Setting} icon={ArrowUp} label={t('video.numerator')}>
        <NumberField
          bind:value={draft.video.frameRate.num}
          label={t('video.numerator')}
          min={1}
          max={MAX_FRACTION_TERM}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={ArrowDown} label={t('video.denominator')}>
        <NumberField
          bind:value={draft.video.frameRate.den}
          label={t('video.denominator')}
          min={1}
          max={MAX_FRACTION_TERM}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Equal} label={t('video.fpsResult')}>
        <span class="result">{fps(draft.video.frameRate)}</span>
      </FormRow>
    {/if}
  </SettingGroup>
</SettingGroups>

<style>
  .result {
    color: var(--color-text-secondary);
    font: var(--text-mono);
  }
</style>
