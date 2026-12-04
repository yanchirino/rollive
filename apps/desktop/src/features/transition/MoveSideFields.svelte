<script lang="ts">
  import Select from '$src/shared/ui/Select.svelte';
  import Slider from '$src/shared/ui/Slider.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import type { MoveSide } from '$src/shared/bindings/MoveSide';
  import MovePathFields from './MovePathFields.svelte';
  import { MOVE_LIMITS } from './MOVE_LIMITS';
  import { MOVE_POSITIONS } from './MOVE_POSITIONS';

  interface Props {
    side: MoveSide;
    onchange: (side: MoveSide) => void;
  }

  let { side, onchange }: Props = $props();
</script>

<FormRow layout={FormRowLayout.Property} label={t('transition.position')}>
  <Select
    value={side.position}
    label={t('transition.position')}
    options={labelledOptions(MOVE_POSITIONS)}
    onchange={(position) => onchange({ ...side, position })}
  />
</FormRow>
<Slider
  label={t('transition.zoom')}
  value={side.zoom}
  {...MOVE_LIMITS.zoom}
  display={(value) => t('filters.percent', { value })}
  onchange={(zoom) => onchange({ ...side, zoom })}
/>
<FormRow layout={FormRowLayout.Property} label={t('transition.moveFade')}>
  <Toggle
    checked={side.fade}
    label={t('transition.moveFade')}
    onchange={(fade) => onchange({ ...side, fade })}
  />
</FormRow>
<MovePathFields path={side.path} onchange={(path) => onchange({ ...side, path })} />
