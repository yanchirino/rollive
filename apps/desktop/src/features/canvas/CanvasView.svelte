<script lang="ts">
  import { isTypingTarget } from '$src/shared/dom/isTypingTarget';
  import TallyDot from '$src/shared/ui/TallyDot.svelte';
  import type { TallyTone } from '$src/shared/ui/TallyTone';
  import type { Snippet } from 'svelte';
  import { EyeOff } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import type { MenuItem } from '$src/shared/ui/MenuItem';
  import { canvasFormats } from '../studio/canvasFormats';
  import type { StudioCanvas } from '../studio/StudioCanvas';
  import type { Size } from '../transform/Size';
  import { LAYER_CLIP } from '$src/shared/ui/layerMarks';
  import { previewLayer, syncLayers } from './previewLayers';
  import { previewZoom } from './zoom/previewZoom.svelte';
  import { stepZoom } from './zoom/stepZoom';
  import { zoomScale } from './zoom/zoomScale';

  interface Props {
    label: string;
    /** Canvas the view belongs to, named when there is more than one. */
    format?: StudioCanvas;
    tone: TallyTone;
    onAir?: boolean;
    /** Sizes that let the user zoom and pan this view. */
    zoom?: { canvas: Size; output: Size };
    /** Width over height of the picture. */
    ratio?: number;
    /** Another canvas is the one being edited. */
    dimmed?: boolean;
    /** Right-click menu of the view itself, outside any item on it. */
    menu?: () => MenuItem[];
    /** The picture is turned off: a placeholder stands in its place. */
    disabled?: boolean;
    /** Native picture shown inside; the tone's own by default. */
    layer?: 'program' | 'preview' | 'vertical' | 'verticalPreview';
    /** Controls at the end of the caption. */
    header?: Snippet;
    children?: Snippet;
  }

  const SPACE = ' ';
  const LANDSCAPE = 16 / 9;

  let {
    label,
    format,
    tone,
    onAir = false,
    zoom,
    ratio = LANDSCAPE,
    dimmed = false,
    layer = tone,
    menu,
    disabled = false,
    header,
    children,
  }: Props = $props();
  let width = $state(0);
  let height = $state(0);
  let panFrom = $state<{ x: number; y: number } | null>(null);
  let hovered = $state(false);

  const scale = $derived(zoom ? zoomScale(previewZoom.choice, zoom.canvas, zoom.output) : null);
  const placed = $derived.by(() => {
    if (!zoom || scale === null) return null;
    const w = (zoom.canvas.width * scale) / window.devicePixelRatio;
    const h = (zoom.canvas.height * scale) / window.devicePixelRatio;
    return {
      width: w,
      height: h,
      left: (width - w) / 2 + previewZoom.pan.x,
      top: (height - h) / 2 + previewZoom.pan.y,
    };
  });

  $effect(() => {
    void placed?.left;
    void placed?.top;
    void placed?.width;
    syncLayers();
  });

  function onkeydown(event: KeyboardEvent) {
    if (!placed || !hovered || event.key !== SPACE || isTypingTarget(event.target)) return;
    event.preventDefault();
    previewZoom.panning = true;
  }

  function onkeyup(event: KeyboardEvent) {
    if (event.key === SPACE) previewZoom.panning = false;
  }

  function onwheel(event: WheelEvent) {
    if (!previewZoom.panning || scale === null || event.deltaY === 0) return;
    event.preventDefault();
    previewZoom.choice = stepZoom(scale, event.deltaY < 0);
  }

  function startPan(event: PointerEvent) {
    if (!previewZoom.panning || !placed) return;
    event.stopPropagation();
    panFrom = { x: event.clientX, y: event.clientY };
  }

  function onpointermove(event: PointerEvent) {
    if (!panFrom) return;
    previewZoom.pan = {
      x: previewZoom.pan.x + event.clientX - panFrom.x,
      y: previewZoom.pan.y + event.clientY - panFrom.y,
    };
    panFrom = { x: event.clientX, y: event.clientY };
  }
</script>

<svelte:window
  onkeydowncapture={onkeydown}
  {onkeyup}
  {onpointermove}
  onpointerup={() => (panFrom = null)}
/>

<figure class="canvas" style:--ratio={ratio}>
  <figcaption>
    {#if tone === 'program'}<TallyDot {tone} {onAir} />{/if}
    {#if format}<span class="format {tone}">
        <Icon icon={canvasFormats[format].icon} size={14} />
      </span>{/if}
    <strong class={tone}>{label}{format ? ` · ${t(canvasFormats[format].label)}` : ''}</strong>
    {#if header}<span class="header">{@render header()}</span>{/if}
  </figcaption>
  <div
    class="viewport"
    class:zoomed={placed}
    class:panning={previewZoom.panning && placed}
    bind:clientWidth={width}
    bind:clientHeight={height}
    role="presentation"
    {...{ [LAYER_CLIP]: '' }}
    onpointerdowncapture={startPan}
    onpointerenter={() => (hovered = true)}
    onpointerleave={() => (hovered = false)}
    oncontextmenu={(e) => menu && openContextMenu(e, menu())}
    {onwheel}
  >
    {#if disabled}
      <div class="frame off {tone}">
        <span class="placeholder">
          <Icon icon={EyeOff} size={20} />{t('studio.previewDisabled')}
        </span>
      </div>
    {:else}
      <div
        class="frame {tone}"
        class:dimmed
        style:width={placed && `${placed.width}px`}
        style:height={placed && `${placed.height}px`}
        style:left={placed && `${placed.left}px`}
        style:top={placed && `${placed.top}px`}
        use:previewLayer={() => ({ type: layer })}
      >
        {@render children?.()}
      </div>
    {/if}
  </div>
</figure>

<style>
  .canvas {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-md);
    min-width: 0;
    min-height: 0;
    margin: 0;
  }

  figcaption {
    display: flex;
    flex: none;
    align-items: center;
    height: 28px;
    gap: 6px;
    font: var(--text-caption);
    text-transform: uppercase;
    white-space: nowrap;
  }

  strong {
    font-weight: 600;
  }

  .format {
    display: flex;
  }

  .preview:is(strong, .format) {
    color: var(--color-text-secondary);
  }

  .header {
    margin-left: auto;
    text-transform: none;
  }

  .viewport {
    position: relative;
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    align-items: center;
    min-height: 0;
  }

  .viewport.zoomed {
    flex: 1;
    overflow: hidden;
  }

  .viewport.panning {
    cursor: grab;
  }

  /* Fits the frame in both the width and the height left for the canvases. */
  .frame {
    position: relative;
    width: min(100%, calc((100cqh - var(--caption-height)) * var(--ratio)));
    aspect-ratio: var(--ratio);
    border: 2px solid;
  }

  .zoomed .frame {
    position: absolute;
    aspect-ratio: auto;
  }

  .frame.program {
    border-color: var(--color-program);
  }

  .frame.preview {
    border-color: var(--color-preview);
  }

  .frame.dimmed {
    border-color: var(--color-border-default);
  }

  .frame.off {
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .placeholder {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-sm);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
  }
</style>
