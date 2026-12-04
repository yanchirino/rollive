<script lang="ts">
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { ZOOM_LEVELS } from './ZOOM_LEVELS';
  import type { ZoomChoice } from './ZoomChoice';
  import { ZoomMode } from './ZoomMode';
  import { previewZoom, setZoom } from './previewZoom.svelte';

  const options = $derived<{ value: ZoomChoice; label: string }[]>([
    { value: ZoomMode.Fit, label: t('zoom.fit') },
    { value: ZoomMode.Canvas, label: t('zoom.canvas') },
    { value: ZoomMode.Output, label: t('zoom.output') },
    ...ZOOM_LEVELS.map((value) => ({ value, label: t('zoom.percent', { value }) })),
  ]);
</script>

<Select value={previewZoom.choice} label={t('zoom.label')} {options} onchange={setZoom} />
