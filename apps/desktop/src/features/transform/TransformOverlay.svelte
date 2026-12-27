<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import { onDestroy } from 'svelte';
  import { pinch, type Pinch } from '$src/shared/dom/pinch';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import type { SceneItem } from '$src/shared/bindings/SceneItem';
  import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
  import type { Transform } from '$src/shared/bindings/Transform';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { controlKey } from '$src/shared/platform/controlKey';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { hasVideo } from '../sources/properties/hasVideo';
  import { itemMenuItems } from '../sources/menu/itemMenuItems';
  import { sizeOf } from '../sources/size/sizeOf';
  import type { HandleMode } from './DragMode';
  import { handles, type Handle } from './Handle';
  import type { Area } from './Area';
  import type { MovedItem } from './MovedItem';
  import type { Point } from './Point';
  import type { Size } from './Size';
  import { applyDrag } from './applyDrag';
  import { clickSelection } from './clickSelection';
  import { commitTransforms } from './commitTransforms';
  import { pagedKind, pageResize } from './pageResize';
  import { previewZoom } from '../canvas/zoom/previewZoom.svelte';
  import { StudioCanvas } from '../studio/StudioCanvas';
  import { applySceneCommand } from '../setups/setupStore.svelte';
  import { editableItems } from './editableItems';
  import { boundsOf } from './boundsOf';
  import { frameCorners } from './frameCorners';
  import { itemArea } from './itemArea';
  import { moveItems } from './moveItems';
  import { nudge } from './nudge';
  import { outline } from './outline';
  import { outsideParts } from './outsideParts';
  import { select, selectedIn, toggleSelected } from './selection.svelte';
  import { spacingGuides } from './spacingGuides';
  import { touchesArea } from './touchesArea';
  import { transformSelected } from './transformSelected';
  import { wheelFactor } from './wheelFactor';
  import { zoomAt } from './zoomAt';

  interface Props {
    scene: Scene;
    collection: SceneCollection;
    canvas: Size;
    /** The studio view this overlay edits. */
    view?: StudioCanvas;
  }

  type Drag =
    | {
        type: 'move';
        items: MovedItem[];
        origin: Point;
        moved: boolean;
        /** Selected instead if the press turns out to be a click. */
        clicked: SceneItemId[];
      }
    | {
        type: 'handle';
        item: SceneItemId;
        mode: HandleMode;
        start: Transform;
        origin: Point;
      }
    | { type: 'box'; origin: Point; to: Point; add: boolean; toggle: boolean };

  /** A shorter move is the hand shaking during a click. */
  const CLICK_TOLERANCE_PX = 3;

  /** A pause this long ends a scroll or pinch and saves it as one undo step. */
  const ZOOM_SETTLE_MS = 250;

  let { scene, collection, canvas, view = StudioCanvas.Main }: Props = $props();
  let frame = $state<HTMLDivElement>();
  let drag = $state<Drag>();
  let drafts = $state<Record<SceneItemId, Transform>>({});
  let settling: ReturnType<typeof setTimeout> | undefined;

  const sources = $derived(collection.sources);
  const selected = $derived(selectedIn(scene.id));
  const framed = (item: SceneItem) => {
    const kind = sources.find((s) => s.id === item.source)?.kind;
    return item.visible && kind !== undefined && hasVideo(kind);
  };
  const sizeOfItem = (item: SceneItem) => sizeOf(item.source, sources);
  const shown = (item: SceneItem) => drafts[item.id] ?? item.transform;
  const focused = $derived.by(() => {
    if (selected.length !== 1) return null;
    const item = scene.items.find((i) => i.id === selected[0]);
    if (!item || item.locked || !framed(item)) return null;
    return { area: itemArea(shown(item), sizeOfItem(item)), size: sizeOfItem(item) };
  });
  const joint = $derived.by((): Area | null => {
    const picked = scene.items.filter((i) => selected.includes(i.id) && framed(i));
    if (picked.length < 2) return null;
    return boundsOf(picked.flatMap((i) => frameCorners(shown(i), sizeOfItem(i))));
  });
  const band = $derived.by((): Area | null => {
    if (drag?.type !== 'box') return null;
    const [x0, y0] = drag.origin;
    const [x1, y1] = drag.to;
    return {
      x: Math.min(x0, x1),
      y: Math.min(y0, y1),
      width: Math.abs(x1 - x0),
      height: Math.abs(y1 - y0),
    };
  });

  function pixelSize(): number {
    const width = frame?.getBoundingClientRect().width;
    return width ? canvas.width / width : 1;
  }

  function toCanvas(event: Pick<MouseEvent, 'clientX' | 'clientY'>): Point {
    const r = frame?.getBoundingClientRect();
    const k = pixelSize();
    return [(event.clientX - (r?.left ?? 0)) * k, (event.clientY - (r?.top ?? 0)) * k];
  }

  /** The scene with what a gesture has not saved yet. */
  const drafted = () => ({
    ...scene,
    items: scene.items.map((i) => ({ ...i, transform: shown(i) })),
  });

  async function saveZoom() {
    if (settling === undefined) return;
    clearTimeout(settling);
    settling = undefined;
    const zoomed = Object.entries(drafts).map(([item, transform]) => ({ item, transform }));
    await commitTransforms(scene.id, zoomed);
    if (!drag && settling === undefined) drafts = {};
  }

  /** Zooms the selection around the pointer; false when the pointer is not over any of it. */
  function zoomSelection(factor: number, at: Point): boolean {
    if (drag || previewZoom[view].panning) return false;
    const items = editableItems(drafted(), selected, sources);
    const under: Area = { x: at[0], y: at[1], width: 0, height: 0 };
    if (!items.some((i) => touchesArea(frameCorners(i.transform, i.source), under))) return false;
    drafts = Object.fromEntries(
      items.map((i) => [i.id, zoomAt(i.transform, i.source, factor, at)]),
    );
    clearTimeout(settling);
    settling = setTimeout(() => void saveZoom(), ZOOM_SETTLE_MS);
    return true;
  }

  function onwheel(event: WheelEvent) {
    if (event.deltaY !== 0 && zoomSelection(wheelFactor(event), toCanvas(event))) {
      event.preventDefault();
    }
  }

  const onpinch = (step: Pinch) => zoomSelection(step.factor, toCanvas(step));

  onDestroy(() => void saveZoom());

  function beginMove(event: PointerEvent, item: SceneItem) {
    event.stopPropagation();
    frame?.focus();
    if (controlKey(event)) {
      toggleSelected(scene.id, item.id);
      return;
    }
    const opensMenu = event.button !== 0 || event.ctrlKey;
    const clicked = opensMenu ? [item.id] : clickSelection(selected, item.id);
    if (!selected.includes(item.id)) select(scene.id, [item.id]);
    const items = editableItems(drafted(), selectedIn(scene.id), sources);
    void saveZoom();
    drag = { type: 'move', items, clicked, origin: toCanvas(event), moved: false };
  }

  function beginHandle(event: PointerEvent, item: SceneItem, mode: HandleMode) {
    event.stopPropagation();
    drag = { type: 'handle', item: item.id, mode, start: shown(item), origin: toCanvas(event) };
    void saveZoom();
  }

  function beginBox(event: PointerEvent) {
    frame?.focus();
    const at = toCanvas(event);
    drag = { type: 'box', origin: at, to: at, add: event.shiftKey, toggle: controlKey(event) };
  }

  function onpointermove(event: PointerEvent) {
    if (!drag) return;
    const pointer = toCanvas(event);
    const [dx, dy] = [pointer[0] - drag.origin[0], pointer[1] - drag.origin[1]];
    if (drag.type === 'box') {
      drag.to = pointer;
    } else if (drag.type === 'move') {
      if (!drag.moved && Math.hypot(dx, dy) < CLICK_TOLERANCE_PX * pixelSize()) return;
      drag.moved = true;
      const moving = drag.items.map((i) => i.id);
      const others = scene.items
        .filter((other) => !moving.includes(other.id) && framed(other))
        .map((other) => outline(other.transform, sizeOfItem(other)));
      const moved = moveItems(drag.items, dx, dy, controlKey(event), canvas, others);
      drafts = Object.fromEntries(moved.map((m) => [m.item, m.transform]));
    } else {
      const id = drag.item;
      const item = scene.items.find((i) => i.id === id);
      // A page that re-lays out at any size stretches freely: its text never distorts.
      const paged = pagedKind(sources.find((s) => s.id === item?.source)) !== null;
      const keys = { shift: event.shiftKey !== paged, control: controlKey(event) };
      const context = { canvas, source: item && sizeOfItem(item) };
      drafts = { [id]: applyDrag(drag.start, drag.mode, { dx, dy, pointer, ...keys }, context) };
    }
  }

  function boxed(area: Area): SceneItemId[] {
    return scene.items
      .filter((i) => framed(i) && !i.locked)
      .filter((i) => touchesArea(frameCorners(i.transform, sizeOfItem(i)), area))
      .map((i) => i.id);
  }

  async function onpointerup() {
    const done = drag;
    const swept = band;
    const changed = Object.entries(drafts).map(([item, transform]) => ({ item, transform }));
    drag = undefined;
    if (done?.type === 'box' && swept) {
      const hits = swept.width > 0 || swept.height > 0 ? boxed(swept) : [];
      const kept = done.add || done.toggle ? selected : [];
      const toggled = done.toggle ? hits.filter((id) => !selected.includes(id)) : hits;
      const dropped = done.toggle ? hits.filter((id) => selected.includes(id)) : [];
      select(
        scene.id,
        [...new Set([...kept, ...toggled])].filter((id) => !dropped.includes(id)),
      );
    } else if (done?.type === 'move' && !done.moved) {
      select(scene.id, done.clicked);
    }
    const resized = done?.type === 'handle' && done.mode.type === 'resize' ? changed[0] : undefined;
    const source = sources.find(
      (s) => s.id === scene.items.find((i) => i.id === resized?.item)?.source,
    );
    const kind = pagedKind(source);
    const paged = resized && source && kind && pageResize(kind, resized.transform);
    if (paged && source) {
      await applySceneCommand({ op: 'updateSource', source: source.id, kind: paged.kind });
      await commitTransforms(scene.id, [{ item: resized.item, transform: paged.transform }]);
    } else if (changed.length > 0) {
      await commitTransforms(scene.id, changed);
    }
    drafts = {};
  }

  function onkeydown(event: KeyboardEvent) {
    const step = nudge(event);
    if (!step) return;
    event.preventDefault();
    const [dx, dy] = step;
    void transformSelected(scene, sources, (i) => ({
      ...i.transform,
      x: i.transform.x + dx,
      y: i.transform.y + dy,
    }));
  }

  function oncontextmenu(event: MouseEvent, item: SceneItem) {
    if (!selected.includes(item.id)) select(scene.id, [item.id]);
    openContextMenu(event, itemMenuItems({ collection, scene, item, canvas }));
  }

  function edgeMode(event: PointerEvent, handle: Handle): HandleMode {
    return event.altKey ? { type: 'crop', handle } : { type: 'resize', handle };
  }

  const percentOf = (value: number, whole: number) => `${(value / whole) * PERCENT}%`;

  function area(a: Area) {
    return (
      `left:${percentOf(a.x, canvas.width)};top:${percentOf(a.y, canvas.height)};` +
      `width:${percentOf(a.width, canvas.width)};height:${percentOf(a.height, canvas.height)}`
    );
  }

  /** The frame turns around the item's anchor, as the picture does. */
  function box(a: Area, transform: Transform) {
    const x = a.width > 0 ? percentOf(transform.x - a.x, a.width) : '0%';
    const y = a.height > 0 ? percentOf(transform.y - a.y, a.height) : '0%';
    return `${area(a)};rotate:${transform.rotation}deg;transform-origin:${x} ${y}`;
  }

  function point(x: number, y: number) {
    return `left:${percentOf(x, canvas.width)};top:${percentOf(y, canvas.height)}`;
  }
</script>

<svelte:window {onpointermove} {onpointerup} />

<div
  class="overlay"
  bind:this={frame}
  role="toolbar"
  aria-label={t('studio.canvas')}
  tabindex="0"
  onpointerdown={beginBox}
  {onkeydown}
  {onwheel}
  use:pinch={onpinch}
>
  {#each scene.items as item, index (item.id)}
    {#if framed(item)}
      {@const transform = shown(item)}
      {@const itemBox = itemArea(transform, sizeOfItem(item))}
      {#if selected.includes(item.id)}
        {#each outsideParts(transform, itemBox, canvas) as part, n (n)}
          <span class="outside" style={area(part)}></span>
        {/each}
      {/if}
      <div
        class="item"
        class:selected={selected.includes(item.id)}
        class:locked={item.locked}
        class:crop-left={transform.crop.left > 0}
        class:crop-top={transform.crop.top > 0}
        class:crop-right={transform.crop.right > 0}
        class:crop-bottom={transform.crop.bottom > 0}
        style={box(itemBox, transform)}
        role="button"
        tabindex="-1"
        aria-label="item-{index}"
        aria-pressed={selected.includes(item.id)}
        onpointerdown={(e) => beginMove(e, item)}
        oncontextmenu={(e) => oncontextmenu(e, item)}
      >
        {#if selected.includes(item.id) && !item.locked}
          {#each handles as handle (handle)}
            <span
              class="handle {handle}"
              role="presentation"
              data-handle={handle}
              onpointerdown={(e) => beginHandle(e, item, edgeMode(e, handle))}
            ></span>
          {/each}
          <span
            class="rotate"
            role="presentation"
            data-handle="rotate"
            onpointerdown={(e) => beginHandle(e, item, { type: 'rotate' })}
          ></span>
        {/if}
      </div>
    {/if}
  {/each}
  {#if joint}<span class="joint" style={area(joint)}></span>{/if}
  {#if band}<span class="band" style={area(band)}></span>{/if}
  {#if focused}
    {#each spacingGuides(focused.area, canvas) as guide, n (n)}
      <span
        class="guide"
        class:vertical={guide.from.x === guide.to.x}
        style={area({
          x: guide.from.x,
          y: guide.from.y,
          width: guide.to.x - guide.from.x,
          height: guide.to.y - guide.from.y,
        })}
      ></span>
      <span
        class="label"
        style={point((guide.from.x + guide.to.x) / 2, (guide.from.y + guide.to.y) / 2)}
      >
        {t('transform.pixels', { value: guide.length })}
      </span>
    {/each}
    {#if focused.size}
      <span class="size" style={point(focused.area.x, focused.area.y)}>
        {t('transform.sizeMap', {
          source: `${focused.size.width}×${focused.size.height}`,
          scene: `${Math.round(focused.area.width)}×${Math.round(focused.area.height)}`,
        })}
      </span>
    {/if}
  {/if}
</div>

<style>
  /* Items may sit partly outside the canvas, so their boxes and handles stay reachable. */
  .overlay {
    position: absolute;
    inset: 0;
    overflow: visible;
    outline: none;
  }

  /* What falls outside the canvas is not on air; stripes mark it. */
  .outside {
    position: absolute;
    background: repeating-linear-gradient(
      -45deg,
      color-mix(in srgb, var(--color-text-tertiary) 35%, transparent) 0 2px,
      transparent 2px 10px
    );
    pointer-events: none;
  }

  .band {
    position: absolute;
    border: 1px dashed var(--color-accent-default);
    background: color-mix(in srgb, var(--color-accent-default) 10%, transparent);
    pointer-events: none;
  }

  .joint {
    position: absolute;
    outline: 1px dashed var(--color-accent-default);
    outline-offset: 4px;
    pointer-events: none;
  }

  .guide {
    position: absolute;
    height: 0;
    border-top: 1px solid var(--color-accent-default);
    pointer-events: none;
  }

  .guide.vertical {
    width: 0;
    border-top: none;
    border-left: 1px solid var(--color-accent-default);
  }

  .label,
  .size {
    position: absolute;
    padding: 1px var(--space-xs);
    border-radius: var(--radius-sm);
    font: var(--text-mono-small);
    white-space: nowrap;
    pointer-events: none;
  }

  .label {
    color: var(--color-text-primary);
    background: var(--color-bg-canvas);
    translate: -50% -50%;
  }

  .size {
    margin: var(--space-xs);
    color: var(--color-text-on-accent);
    background: var(--color-accent-default);
  }

  .item {
    position: absolute;
    outline: 1px dashed transparent;
    cursor: move;
  }

  .item:hover {
    outline-color: color-mix(in srgb, var(--color-accent-default) 60%, transparent);
  }

  .item.selected {
    outline: 1px solid var(--color-accent-default);
  }

  /* A cropped side of the selection is marked, so a cut is never mistaken for the picture's edge. */
  .item.selected::after {
    position: absolute;
    inset: -1px;
    border: 0 dashed var(--color-warning-default);
    pointer-events: none;
    content: '';
  }

  .item.crop-left::after {
    border-left-width: 2px;
  }

  .item.crop-top::after {
    border-top-width: 2px;
  }

  .item.crop-right::after {
    border-right-width: 2px;
  }

  .item.crop-bottom::after {
    border-bottom-width: 2px;
  }

  .item.locked {
    cursor: default;
  }

  .handle,
  .rotate {
    position: absolute;
    width: 8px;
    height: 8px;
    margin: -4px;
    border: 1px solid var(--color-accent-default);
    background: var(--color-text-primary);
  }

  .n,
  .s {
    left: 50%;
    cursor: ns-resize;
  }

  .e,
  .w {
    top: 50%;
    cursor: ew-resize;
  }

  .n,
  .ne,
  .nw {
    top: 0;
  }

  .s,
  .se,
  .sw {
    top: 100%;
  }

  .e,
  .ne,
  .se {
    left: 100%;
  }

  .w,
  .nw,
  .sw {
    left: 0;
  }

  .ne,
  .sw {
    cursor: nesw-resize;
  }

  .nw,
  .se {
    cursor: nwse-resize;
  }

  .rotate {
    top: -20px;
    left: 50%;
    border-radius: 50%;
    cursor: grab;
  }
</style>
