<script lang="ts">
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import Field from '$src/shared/ui/Field.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { BrowserSettings } from '$src/shared/bindings/BrowserSettings';
  import BrowserUnavailable from '../browser/BrowserUnavailable.svelte';
  import { CONTENT_SOURCE_RANGES } from './CONTENT_SOURCE_RANGES';
  import { FILE_EXTENSIONS } from './FILE_EXTENSIONS';
  import FilePicker from '$src/shared/ui/FilePicker.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { pagePermissions } from './pagePermissions';

  interface Props {
    browser: BrowserSettings;
  }

  let { browser = $bindable() }: Props = $props();
  const URL_PLACEHOLDER = 'https://';

  function setLocal(local: boolean) {
    browser.input = local ? { type: 'localFile', path: '' } : { type: 'url', url: '' };
  }
</script>

<BrowserUnavailable />
<FormRow label={t('media.localFile')}>
  <Toggle
    checked={browser.input.type === 'localFile'}
    label={t('media.localFile')}
    onchange={setLocal}
  />
</FormRow>
{#if browser.input.type === 'localFile'}
  <FormRow label={t('add.file')}>
    <FilePicker
      path={browser.input.path}
      extensions={FILE_EXTENSIONS.html}
      onpick={(path) => (browser.input = { type: 'localFile', path })}
    />
  </FormRow>
{:else}
  <FormRow label={t('add.url')}>
    <Field bind:value={browser.input.url} label={t('add.url')} placeholder={URL_PLACEHOLDER} mono />
  </FormRow>
{/if}
<FormRow label={t('add.size')}>
  <NumberField
    bind:value={browser.width}
    label={t('add.widthField')}
    suffix={t('units.px')}
    compact
    {...CONTENT_SOURCE_RANGES.browserSize}
  />
  <NumberField
    bind:value={browser.height}
    label={t('add.heightField')}
    suffix={t('units.px')}
    compact
    {...CONTENT_SOURCE_RANGES.browserSize}
  />
</FormRow>
<FormRow label={t('browser.customFps')}>
  <Toggle bind:checked={browser.customFps} label={t('browser.customFps')} />
</FormRow>
{#if browser.customFps}
  <FormRow label={t('browser.fps')}>
    <NumberField
      bind:value={browser.fps}
      label={t('browser.fps')}
      {...CONTENT_SOURCE_RANGES.browserFps}
    />
  </FormRow>
{/if}
<FormRow label={t('browser.permissions')}>
  <Select
    bind:value={browser.pagePermissions}
    label={t('browser.permissions')}
    options={labelledOptions(pagePermissions)}
  />
</FormRow>
<label class="css">
  <span>{t('browser.css')}</span>
  <textarea bind:value={browser.css} aria-label={t('browser.css')} spellcheck="false"></textarea>
</label>
<FormRow label={t('browser.shutdownWhenHidden')}>
  <Toggle bind:checked={browser.shutdownWhenHidden} label={t('browser.shutdownWhenHidden')} />
</FormRow>
<FormRow label={t('browser.refreshWhenActive')}>
  <Toggle bind:checked={browser.refreshWhenActive} label={t('browser.refreshWhenActive')} />
</FormRow>
<FormRow label={t('browser.rerouteAudio')}>
  <Toggle bind:checked={browser.rerouteAudio} label={t('browser.rerouteAudio')} />
</FormRow>

<style>
  .css {
    display: flex;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .css > span {
    flex: none;
    width: 160px;
    padding-top: var(--space-sm);
  }

  textarea {
    flex: 1;
    min-height: 96px;
    padding: var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    color: var(--color-text-primary);
    font: var(--text-mono);
    resize: vertical;
  }
</style>
