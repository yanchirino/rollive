<script lang="ts">
  import { clamp } from '$src/shared/math/clamp';
  import Field from '$src/shared/ui/Field.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
  import type { Kind } from '$src/shared/types/Kind';
  import { LUMA_IMAGES } from './LUMA_IMAGES';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';

  interface Props {
    kind: Kind<TransitionKind, 'lumaWipe'>;
    onchange: (kind: Kind<TransitionKind, 'lumaWipe'>) => void;
  }

  let { kind, onchange }: Props = $props();
  let softness = $derived(String(kind.softness));

  function commitSoftness() {
    const value = Number(softness.replace(',', '.'));
    const valid = Number.isFinite(value) ? clamp(value, 0, 1) : kind.softness;
    softness = String(valid);
    onchange({ ...kind, softness: valid });
  }
</script>

<FormRow layout={FormRowLayout.Property} label={t('transition.lumaImage')}>
  <Select
    value={kind.image}
    label={t('transition.lumaImage')}
    options={labelledOptions(LUMA_IMAGES)}
    onchange={(image) => onchange({ ...kind, image })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.softness')}>
  <span class="short">
    <Field bind:value={softness} label={t('transition.softness')} mono onchange={commitSoftness} />
  </span>
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.invert')}>
  <Toggle
    checked={kind.invert}
    label={t('transition.invert')}
    onchange={(invert) => onchange({ ...kind, invert })}
  />
</FormRow>

<style>
  .short {
    display: flex;
    width: 120px;
  }
</style>
