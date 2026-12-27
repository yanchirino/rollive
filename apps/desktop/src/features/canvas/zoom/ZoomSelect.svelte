<script lang="ts">
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { StudioCanvas } from '../../studio/StudioCanvas';
  import { ZOOM_LEVELS } from './ZOOM_LEVELS';
  import type { ZoomChoice } from './ZoomChoice';
  import { ZoomMode } from './ZoomMode';
  import { previewZoom, setZoom } from './previewZoom.svelte';

  const choice = $derived(previewZoom[StudioCanvas.Main].choice);
  const levels = $derived(
    typeof choice === 'number' && !ZOOM_LEVELS.includes(choice)
      ? [...ZOOM_LEVELS, choice].sort((a, b) => a - b)
      : ZOOM_LEVELS,
  );
  const options = $derived<{ value: ZoomChoice; label: string }[]>([
    { value: ZoomMode.Fit, label: t('zoom.fit') },
    { value: ZoomMode.Canvas, label: t('zoom.canvas') },
    { value: ZoomMode.Output, label: t('zoom.output') },
    ...levels.map((value) => ({ value, label: t('zoom.percent', { value: Math.round(value) }) })),
  ]);
</script>

<Select
  value={choice}
  label={t('zoom.label')}
  {options}
  onchange={(value) => setZoom(StudioCanvas.Main, value)}
/>
