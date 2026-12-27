import { clamp } from '$src/shared/math/clamp';
import { PERCENT } from '$src/shared/units/units';
import { StudioCanvas } from '../../studio/StudioCanvas';
import type { ZoomChoice } from './ZoomChoice';
import { ZoomMode } from './ZoomMode';

const MIN_PERCENT = 5;
const MAX_PERCENT = 800;

interface PreviewZoom {
  choice: ZoomChoice;
  /** Offset of the zoomed canvas from the centre of its space, in CSS pixels. */
  pan: { x: number; y: number };
  /** Held space bar: wheel zooms and dragging pans instead of editing. */
  panning: boolean;
  /** Device pixels per canvas pixel the view shows now, fitted or not. */
  scale: number;
}

const fitted = (): PreviewZoom => ({
  choice: ZoomMode.Fit,
  pan: { x: 0, y: 0 },
  panning: false,
  scale: 1,
});

/** How each canvas's editable view is magnified; what is recorded or streamed never changes. */
export const previewZoom = $state<Record<StudioCanvas, PreviewZoom>>({
  [StudioCanvas.Main]: fitted(),
  [StudioCanvas.Vertical]: fitted(),
});

export function setZoom(canvas: StudioCanvas, choice: ZoomChoice): void {
  const view = previewZoom[canvas];
  view.choice = choice;
  view.pan = { x: 0, y: 0 };
  if (choice === ZoomMode.Fit) view.panning = false;
}

/** Magnifies to `percent` keeping still what is `at` CSS pixels from the centre of the view. */
export function zoomView(canvas: StudioCanvas, percent: number, at = { x: 0, y: 0 }): void {
  const view = previewZoom[canvas];
  const next = clamp(percent, MIN_PERCENT, MAX_PERCENT);
  const by = next / (view.scale * PERCENT);
  view.choice = next;
  view.pan = { x: at.x + (view.pan.x - at.x) * by, y: at.y + (view.pan.y - at.y) * by };
}
