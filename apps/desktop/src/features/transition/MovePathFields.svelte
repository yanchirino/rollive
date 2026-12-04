<script lang="ts">
  import Select from '$src/shared/ui/Select.svelte';
  import Slider from '$src/shared/ui/Slider.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import { formatNumber } from '$src/shared/format/formatNumber';
  import type { MovePath } from '$src/shared/bindings/MovePath';
  import { EASING_FUNCTIONS } from './EASING_FUNCTIONS';
  import { EASING_KINDS } from './EASING_KINDS';
  import { MOVE_LIMITS } from './MOVE_LIMITS';

  interface Props {
    path: MovePath;
    onchange: (path: MovePath) => void;
  }

  let { path, onchange }: Props = $props();
  const CURVE_DIGITS = 2;
</script>

<FormRow layout={FormRowLayout.Property} label={t('transition.easing')}>
  <Select
    value={path.easing.kind}
    label={t('transition.easing')}
    options={labelledOptions(EASING_KINDS)}
    onchange={(kind) => onchange({ ...path, easing: { ...path.easing, kind } })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.easingFunction')}>
  <Select
    value={path.easing.function}
    label={t('transition.easingFunction')}
    options={labelledOptions(EASING_FUNCTIONS)}
    onchange={(fn) => onchange({ ...path, easing: { ...path.easing, function: fn } })}
  />
</FormRow>
<Slider
  label={t('transition.curve')}
  value={path.curve}
  {...MOVE_LIMITS.curve}
  display={(v) => formatNumber(v, CURVE_DIGITS)}
  onchange={(curve) => onchange({ ...path, curve })}
/>
