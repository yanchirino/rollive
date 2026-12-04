<script lang="ts">
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import ColorField from '$src/shared/ui/ColorField.svelte';
  import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
  import type { Kind } from '$src/shared/types/Kind';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';

  interface Props {
    kind: Kind<TransitionKind, 'fadeToColor'>;
    onchange: (kind: Kind<TransitionKind, 'fadeToColor'>) => void;
  }

  const SWITCH_POINT_MAX = 100;

  let { kind, onchange }: Props = $props();
</script>

<FormRow layout={FormRowLayout.Property} label={t('transition.color')}>
  <ColorField
    value={kind.rgba}
    label={t('transition.color')}
    onchange={(rgba) => onchange({ ...kind, rgba })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.switchPoint')}>
  <NumberField
    value={kind.switchPoint}
    label={t('transition.switchPoint')}
    min={0}
    max={SWITCH_POINT_MAX}
    suffix={t('units.percent')}
    onchange={(switchPoint) => onchange({ ...kind, switchPoint })}
  />
</FormRow>
