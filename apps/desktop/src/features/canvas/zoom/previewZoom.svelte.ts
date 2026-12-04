import type { ZoomChoice } from './ZoomChoice';
import { ZoomMode } from './ZoomMode';

interface PreviewZoom {
  choice: ZoomChoice;
  /** Offset of the zoomed canvas from the centre of its space, in CSS pixels. */
  pan: { x: number; y: number };
  /** Held space bar: wheel zooms and dragging pans instead of editing. */
  panning: boolean;
}

export const previewZoom = $state<PreviewZoom>({
  choice: ZoomMode.Fit,
  pan: { x: 0, y: 0 },
  panning: false,
});

export function setZoom(choice: ZoomChoice): void {
  previewZoom.choice = choice;
  previewZoom.pan = { x: 0, y: 0 };
  if (choice === ZoomMode.Fit) previewZoom.panning = false;
}
