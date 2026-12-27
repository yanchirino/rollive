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
  import { previewZoom, zoomView } from './zoom/previewZoom.svelte';
  import { pinch, type Pinch } from '$src/shared/dom/pinch';
  import { PERCENT } from '$src/shared/units/units';
  import { wheelFactor } from '../transform/wheelFactor';
  import { stepZoom } from './zoom/stepZoom';
  import { zoomScale } from './zoom/zoomScale';

  interface Props {
    label: string;
    /** Canvas the view belongs to, named when there is more than one. */
    format?: StudioCanvas;
    tone: TallyTone;
    onAir?: boolean;
    /** Sizes that let the user zoom and pan this view. */
    zoom?: { view: StudioCanvas; canvas: Size; output: Size };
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
  const MIDDLE_BUTTON = 1;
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
  let viewport = $state<HTMLDivElement>();
  let frameWidth = $state(0);
  let panFrom = $state<{ x: number; y: number } | null>(null);
  let hovered = $state(false);

  const view = $derived(zoom && previewZoom[zoom.view]);
  const scale = $derived(zoom && view ? zoomScale(view.choice, zoom.canvas, zoom.output) : null);
  const placed = $derived.by(() => {
    if (!zoom || !view || scale === null) return null;
    const w = (zoom.canvas.width * scale) / window.devicePixelRatio;
    const h = (zoom.canvas.height * scale) / window.devicePixelRatio;
    return {
      width: w,
      height: h,
      left: (width - w) / 2 + view.pan.x,
      top: (height - h) / 2 + view.pan.y,
    };
  });

  $effect(() => {
    void placed?.left;
    void placed?.top;
    void placed?.width;
    syncLayers();
  });

  $effect(() => {
    if (!zoom || !view) return;
    const fitted = (frameWidth * window.devicePixelRatio) / zoom.canvas.width;
    view.scale = scale ?? (fitted || 1);
  });

  function onkeydown(event: KeyboardEvent) {
    if (!view || !placed || !hovered || event.key !== SPACE || isTypingTarget(event.target)) return;
    event.preventDefault();
    view.panning = true;
  }

  function onkeyup(event: KeyboardEvent) {
    if (view && event.key === SPACE) view.panning = false;
  }

  /** Offset of a pointer from the centre of the viewport. */
  function fromCentre(at: Pick<MouseEvent, 'clientX' | 'clientY'>) {
    const r = viewport?.getBoundingClientRect();
    return {
      x: at.clientX - ((r?.left ?? 0) + (r?.width ?? 0) / 2),
      y: at.clientY - ((r?.top ?? 0) + (r?.height ?? 0) / 2),
    };
  }

  /** Over a selected source the overlay takes the wheel first, to zoom the source itself. */
  function onwheel(event: WheelEvent) {
    if (!zoom || !view || event.defaultPrevented) return;
    if (view.panning && event.deltaY !== 0) {
      event.preventDefault();
      zoomView(zoom.view, stepZoom(view.scale, event.deltaY < 0), fromCentre(event));
    } else if (event.ctrlKey) {
      event.preventDefault();
      zoomView(zoom.view, view.scale * PERCENT * wheelFactor(event), fromCentre(event));
    } else if (placed) {
      event.preventDefault();
      view.pan = { x: view.pan.x - event.deltaX, y: view.pan.y - event.deltaY };
    }
  }

  function onpinch(step: Pinch): boolean {
    if (!zoom || !view) return false;
    zoomView(zoom.view, view.scale * PERCENT * step.factor, fromCentre(step));
    return true;
  }

  function startPan(event: PointerEvent) {
    if (!placed || !(view?.panning || event.button === MIDDLE_BUTTON)) return;
    event.preventDefault();
    event.stopPropagation();
    panFrom = { x: event.clientX, y: event.clientY };
  }

  function onpointermove(event: PointerEvent) {
    if (!panFrom || !view) return;
    view.pan = {
      x: view.pan.x + event.clientX - panFrom.x,
      y: view.pan.y + event.clientY - panFrom.y,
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
    class:panning={view?.panning && placed}
    bind:this={viewport}
    bind:clientWidth={width}
    bind:clientHeight={height}
    role="presentation"
    {...{ [LAYER_CLIP]: '' }}
    onpointerdowncapture={startPan}
    onpointerenter={() => (hovered = true)}
    onpointerleave={() => (hovered = false)}
    oncontextmenu={(e) => menu && openContextMenu(e, menu())}
    {onwheel}
    use:pinch={onpinch}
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
        bind:offsetWidth={frameWidth}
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

    /* A source larger than its canvas keeps its handles reachable without covering what is around. */
    clip-path: inset(-24px -8px -8px);
  }

  .viewport.zoomed {
    flex: 1;
    clip-path: none;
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
