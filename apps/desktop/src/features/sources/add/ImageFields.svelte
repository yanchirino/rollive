<script lang="ts">
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { ImageSettings } from '$src/shared/bindings/ImageSettings';
  import { FILE_EXTENSIONS } from './FILE_EXTENSIONS';
  import FilePicker from '$src/shared/ui/FilePicker.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';

  interface Props {
    image: ImageSettings;
  }

  let { image = $bindable() }: Props = $props();
</script>

<FormRow label={t('add.file')}>
  <FilePicker
    path={image.path}
    extensions={FILE_EXTENSIONS.image}
    onpick={(path) => (image.path = path)}
  />
</FormRow>
<FormRow label={t('image.unloadWhenHidden')}>
  <Toggle bind:checked={image.unloadWhenHidden} label={t('image.unloadWhenHidden')} />
</FormRow>
<FormRow label={t('content.linearAlpha')}>
  <Toggle bind:checked={image.linearAlpha} label={t('content.linearAlpha')} />
</FormRow>
