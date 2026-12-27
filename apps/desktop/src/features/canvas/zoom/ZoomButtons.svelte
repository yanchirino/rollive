<script lang="ts">
  import { Maximize, ZoomIn, ZoomOut } from '@lucide/svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { isMac } from '$src/shared/platform/isMac';
  import { PERCENT } from '$src/shared/units/units';
  import type { StudioCanvas } from '../../studio/StudioCanvas';
  import { previewZoom, setZoom, zoomView } from './previewZoom.svelte';
  import { stepZoom } from './stepZoom';
  import { ZoomMode } from './ZoomMode';

  let { canvas }: { canvas: StudioCanvas } = $props();
  const view = $derived(previewZoom[canvas]);
  const key = (name: string) => (isMac() ? `⌘${name}` : `Ctrl+${name}`);
  const step = (up: boolean) => zoomView(canvas, stepZoom(view.scale, up));
</script>

<div class="zoom" role="group" aria-label={t('zoom.label')}>
  <IconButton
    icon={ZoomOut}
    label={t('zoom.out')}
    hint={key('−')}
    placement={TooltipPlacement.Below}
    onclick={() => step(false)}
  />
  <button
    class="value"
    title={t('zoom.actual')}
    aria-label={t('zoom.actual')}
    onclick={() => setZoom(canvas, PERCENT)}
  >
    {t('zoom.percent', { value: Math.round(view.scale * PERCENT) })}
  </button>
  <IconButton
    icon={ZoomIn}
    label={t('zoom.in')}
    hint={key('+')}
    placement={TooltipPlacement.Below}
    onclick={() => step(true)}
  />
  <IconButton
    icon={Maximize}
    label={t('zoom.fit')}
    hint={key('0')}
    placement={TooltipPlacement.Below}
    onclick={() => setZoom(canvas, ZoomMode.Fit)}
  />
</div>

<style>
  .zoom {
    display: flex;
    align-items: center;
    padding: 2px;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    box-shadow: var(--shadow-popover);
  }

  .zoom :global(.icon) {
    width: 26px;
    height: 26px;
    border: none;
    border-radius: var(--radius-sm);
  }

  .value {
    min-width: 42px;
    height: 26px;
    padding: 0;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-primary);
    font: var(--text-mono-small);
    cursor: pointer;
  }

  .value:hover {
    background: var(--color-bg-hover);
  }
</style>
