<script lang="ts">
  import { Film } from '@lucide/svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';
  import type { ProResVariant } from '$src/shared/bindings/ProResVariant';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { PRORES_VARIANT_NAMES } from './proResVariants';

  interface Props {
    encoder: Extract<VideoEncoderSettings, { family: 'proRes' }>;
  }

  let { encoder = $bindable() }: Props = $props();
  const variants = Object.keys(PRORES_VARIANT_NAMES) as ProResVariant[];
</script>

<FormRow layout={FormRowLayout.Setting} icon={Film} label={t('encoder.variant')}>
  <Select
    bind:value={encoder.variant}
    label={t('encoder.variant')}
    options={variants.map((v) => ({ value: v, label: PRORES_VARIANT_NAMES[v] }))}
  />
</FormRow>
