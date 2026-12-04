<script lang="ts">
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { TextInput } from '$src/shared/bindings/TextInput';
  import type { TextSettings } from '$src/shared/bindings/TextSettings';
  import ColorField from '$src/shared/ui/ColorField.svelte';
  import { CONTENT_SOURCE_RANGES } from './CONTENT_SOURCE_RANGES';
  import { FILE_EXTENSIONS } from './FILE_EXTENSIONS';
  import FilePicker from '$src/shared/ui/FilePicker.svelte';
  import type { FontFamily } from '$src/shared/bindings/FontFamily';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { TEXT_STYLES } from './TEXT_STYLES';
  import { fontFamilies } from './fontFamilies';

  interface Props {
    text: TextSettings;
  }

  let { text = $bindable() }: Props = $props();
  const SYSTEM_FACE = '';
  let families = $state<FontFamily[]>([]);

  $effect(() => {
    void fontFamilies().then((list) => (families = list));
  });

  const origins: readonly { value: TextInput['type']; label: string }[] = $derived([
    { value: 'manual', label: t('text.origin.manual') },
    { value: 'file', label: t('text.origin.file') },
  ]);
  const faces = $derived.by(() => {
    const names = families.map((f) => f.name);
    const saved = text.font.face;
    const listed = saved === SYSTEM_FACE || names.includes(saved) ? names : [saved, ...names];
    return [
      { value: SYSTEM_FACE, label: t('text.systemFont') },
      ...listed.map((name) => ({ value: name, label: name })),
    ];
  });
  const styles = $derived.by(() => {
    const own = families.find((f) => f.name === text.font.face)?.styles ?? TEXT_STYLES;
    const listed = own.includes(text.font.style) ? own : [text.font.style, ...own];
    return listed.map((style) => ({ value: style, label: style }));
  });

  function setOrigin(origin: TextInput['type']) {
    if (origin === text.input.type) return;
    text.input = origin === 'file' ? { type: 'file', path: '' } : { type: 'manual', text: '' };
    if (origin === 'manual') text.logMode = false;
  }

  function setFace(face: string) {
    const own = families.find((f) => f.name === face)?.styles ?? TEXT_STYLES;
    if (!own.includes(text.font.style)) text.font.style = own[0] ?? TEXT_STYLES[0] ?? '';
  }
</script>

<FormRow label={t('text.origin')}>
  <Segmented
    value={text.input.type}
    label={t('text.origin')}
    options={origins}
    onchange={setOrigin}
  />
</FormRow>
{#if text.input.type === 'manual'}
  <label class="area">
    <span>{t('add.textField')}</span>
    <textarea bind:value={text.input.text} aria-label={t('add.textField')}></textarea>
  </label>
{:else}
  <FormRow label={t('add.file')}>
    <FilePicker
      path={text.input.path}
      extensions={FILE_EXTENSIONS.text}
      onpick={(path) => (text.input = { type: 'file', path })}
    />
  </FormRow>
  <FormRow label={t('text.logMode')}>
    <Toggle bind:checked={text.logMode} label={t('text.logMode')} />
  </FormRow>
  {#if text.logMode}
    <FormRow label={t('text.logLines')}>
      <NumberField
        bind:value={text.logLines}
        label={t('text.logLines')}
        {...CONTENT_SOURCE_RANGES.logLines}
      />
    </FormRow>
  {/if}
{/if}
<FormRow label={t('text.font')}>
  <Select bind:value={text.font.face} label={t('text.font')} options={faces} onchange={setFace} />
</FormRow>
<FormRow label={t('text.style')}>
  <Select bind:value={text.font.style} label={t('text.style')} options={styles} />
</FormRow>
<FormRow label={t('add.size')}>
  <NumberField
    bind:value={text.font.size}
    label={t('add.size')}
    {...CONTENT_SOURCE_RANGES.fontSize}
  />
</FormRow>
<FormRow label={t('text.color1')}>
  <ColorField bind:value={text.color1} label={t('text.color1')} />
</FormRow>
<FormRow label={t('text.color2')}>
  <ColorField bind:value={text.color2} label={t('text.color2')} />
</FormRow>
<FormRow label={t('text.outline')}>
  <Toggle bind:checked={text.outline} label={t('text.outline')} />
</FormRow>
<FormRow label={t('text.dropShadow')}>
  <Toggle bind:checked={text.dropShadow} label={t('text.dropShadow')} />
</FormRow>
<FormRow label={t('text.customWidth')}>
  <NumberField
    bind:value={text.customWidth}
    label={t('text.customWidth')}
    suffix={t('units.px')}
    {...CONTENT_SOURCE_RANGES.customWidth}
  />
</FormRow>
<FormRow label={t('text.wordWrap')}>
  <Toggle bind:checked={text.wordWrap} label={t('text.wordWrap')} />
</FormRow>
<FormRow label={t('text.antialiasing')}>
  <Toggle bind:checked={text.antialiasing} label={t('text.antialiasing')} />
</FormRow>

<style>
  .area {
    display: flex;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .area > span {
    flex: none;
    width: 160px;
    padding-top: var(--space-sm);
  }

  textarea {
    flex: 1;
    min-height: 72px;
    padding: var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    color: var(--color-text-primary);
    font: var(--text-body);
    resize: vertical;
  }
</style>
