import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { LAYER_CLIP, LAYER_HOST } from '$src/shared/ui/layerMarks';
import type { LayerKind } from '$src/shared/bindings/LayerKind';
import type { PreviewLayer } from '$src/shared/bindings/PreviewLayer';
import { cssColor } from './cssColor';

export const WINDOW_TOKEN = '--color-bg-canvas';
const HOLE = 'data-hole';
// Capture catches scrolling in any container, not just the page.
const SCROLL_OPTIONS = { capture: true, passive: true } as const;

interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

function intersect(a: Rect, b: Rect): Rect {
  const x = Math.max(a.x, b.x);
  const y = Math.max(a.y, b.y);
  const width = Math.max(0, Math.min(a.x + a.width, b.x + b.width) - x);
  const height = Math.max(0, Math.min(a.y + a.height, b.y + b.height) - y);
  return { x, y, width, height };
}

// Nested clips (a viewport inside a scrolling window) each cut the layer, so they intersect.
function clipOf(node: HTMLElement): Rect | undefined {
  let clip: Rect | undefined;
  for (let c = node.parentElement?.closest(`[${LAYER_CLIP}]`); c;) {
    const r = c.getBoundingClientRect();
    clip = clip ? intersect(clip, r) : { x: r.x, y: r.y, width: r.width, height: r.height };
    c = c.parentElement?.closest(`[${LAYER_CLIP}]`);
  }
  return clip;
}

const registered = new Map<HTMLElement, () => LayerKind>();
let scheduled = false;

function layers(): PreviewLayer[] {
  const window_ = {
    kind: { type: 'fill', rgba: cssColor(WINDOW_TOKEN) } as const,
    x: 0,
    y: 0,
    width: window.innerWidth,
    height: window.innerHeight,
  };
  const holed = [...registered.keys()].some((node) => hostOf(node)?.hasAttribute(HOLE));
  const shown = [...registered].filter(([node]) => !holed || hostOf(node)?.hasAttribute(HOLE));
  const rest = shown.map(([node, kind]) => {
    const r = node.getBoundingClientRect();
    const clip = clipOf(node);
    return {
      kind: kind(),
      x: r.x,
      y: r.y,
      width: r.width,
      height: r.height,
      ...(clip && { clip }),
    };
  });
  // Fills paint before canvases so a stage never covers its program view.
  rest.sort((a, b) => Number(a.kind.type !== 'fill') - Number(b.kind.type !== 'fill'));
  return [window_, ...rest];
}

// The native surface sits under the webview, so an overlay above a layer gets a see-through
// hole (a CSS mask) where that layer is; layers behind the overlay stop drawing meanwhile.
function hostOf(node: HTMLElement): HTMLElement | null | undefined {
  return node.parentElement?.closest<HTMLElement>(`[${LAYER_HOST}]`);
}

// A window opened inside another needs the hole through its parent's backdrop as well.
function punchHoles(): void {
  const holes = new Map<HTMLElement, Rect>();
  for (const [node, kind] of registered) {
    if (kind().type === 'fill') continue;
    const box = node.getBoundingClientRect();
    const clip = clipOf(node);
    const rect = clip ? intersect(box, clip) : box;
    for (let host = hostOf(node); host; host = hostOf(host)) holes.set(host, rect);
  }
  for (const host of document.querySelectorAll<HTMLElement>(`[${LAYER_HOST}]`)) {
    const rect = holes.get(host);
    if (!rect) {
      host.removeAttribute(HOLE);
      continue;
    }
    host.setAttribute(HOLE, '');
    host.style.setProperty('--hole-x', `${rect.x}px`);
    host.style.setProperty('--hole-y', `${rect.y}px`);
    host.style.setProperty('--hole-w', `${rect.width}px`);
    host.style.setProperty('--hole-h', `${rect.height}px`);
  }
}

export function syncLayers(): void {
  if (scheduled) return;
  scheduled = true;
  requestAnimationFrame(() => {
    scheduled = false;
    punchHoles();
    void call(Command.SetPreviewLayers, { layers: layers() });
  });
}

/** Marks `node` as a native layer; its rectangle is resent whenever layout changes. */
export function previewLayer(node: HTMLElement, kind: () => LayerKind) {
  if (registered.size === 0) window.addEventListener('scroll', syncLayers, SCROLL_OPTIONS);
  registered.set(node, kind);
  const observer = new ResizeObserver(syncLayers);
  observer.observe(node);
  syncLayers();
  return {
    destroy() {
      observer.disconnect();
      registered.delete(node);
      if (registered.size === 0) window.removeEventListener('scroll', syncLayers, SCROLL_OPTIONS);
      syncLayers();
    },
  };
}
