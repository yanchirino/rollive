<script lang="ts">
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { FontFamily } from '$src/shared/bindings/FontFamily';
  import type { TextFont } from '$src/shared/bindings/TextFont';
  import { CONTENT_SOURCE_RANGES } from './CONTENT_SOURCE_RANGES';
  import { TEXT_STYLES } from './TEXT_STYLES';
  import { fontFamilies } from './fontFamilies';

  interface Props {
    font: TextFont;
  }

  let { font = $bindable() }: Props = $props();
  const SYSTEM_FACE = '';
  let families = $state<FontFamily[]>([]);

  $effect(() => {
    void fontFamilies().then((list) => (families = list));
  });

  const faces = $derived.by(() => {
    const names = families.map((f) => f.name);
    const saved = font.face;
    const listed = saved === SYSTEM_FACE || names.includes(saved) ? names : [saved, ...names];
    return [
      { value: SYSTEM_FACE, label: t('text.systemFont') },
      ...listed.map((name) => ({ value: name, label: name })),
    ];
  });
  const styles = $derived.by(() => {
    const own = families.find((f) => f.name === font.face)?.styles ?? TEXT_STYLES;
    const listed = own.includes(font.style) ? own : [font.style, ...own];
    return listed.map((style) => ({ value: style, label: style }));
  });

  function setFace(face: string) {
    const own = families.find((f) => f.name === face)?.styles ?? TEXT_STYLES;
    if (!own.includes(font.style)) font.style = own[0] ?? TEXT_STYLES[0] ?? '';
  }
</script>

<FormRow label={t('text.font')}>
  <Select bind:value={font.face} label={t('text.font')} options={faces} onchange={setFace} />
</FormRow>
<FormRow label={t('text.style')}>
  <Select bind:value={font.style} label={t('text.style')} options={styles} />
</FormRow>
<FormRow label={t('add.size')}>
  <NumberField
    bind:value={font.size}
    label={t('add.size')}
    suffix={t('units.px')}
    {...CONTENT_SOURCE_RANGES.fontSize}
  />
</FormRow>
