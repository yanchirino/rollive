<script lang="ts">
  import ColorField from '$src/shared/ui/ColorField.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { FeaturedSettings } from '$src/shared/bindings/FeaturedSettings';
  import BrowserUnavailable from '../browser/BrowserUnavailable.svelte';
  import FontFields from './FontFields.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import { CONTENT_SOURCE_RANGES } from './CONTENT_SOURCE_RANGES';
  import { overlayStyles } from './overlayStyles';

  interface Props {
    featured: FeaturedSettings;
  }

  let { featured = $bindable() }: Props = $props();
</script>

<BrowserUnavailable />
<FormRow label={t('add.size')}>
  <NumberField
    bind:value={featured.width}
    label={t('add.widthField')}
    suffix={t('units.px')}
    compact
    {...CONTENT_SOURCE_RANGES.overlaySize}
  />
  <NumberField
    bind:value={featured.height}
    label={t('add.heightField')}
    suffix={t('units.px')}
    compact
    {...CONTENT_SOURCE_RANGES.overlaySize}
  />
</FormRow>
<FormRow label={t('overlay.style')}>
  <Select
    bind:value={featured.style}
    label={t('overlay.style')}
    options={labelledOptions(overlayStyles)}
  />
</FormRow>
<FormRow label={t('overlay.accent')}>
  <ColorField bind:value={featured.accent} label={t('overlay.accent')} />
</FormRow>
<FontFields bind:font={featured.font} />
