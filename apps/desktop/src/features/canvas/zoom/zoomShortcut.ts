import { controlKey } from '$src/shared/platform/controlKey';
import type { StudioCanvas } from '../../studio/StudioCanvas';
import { previewZoom, setZoom, zoomView } from './previewZoom.svelte';
import { stepZoom } from './stepZoom';
import { ZoomMode } from './ZoomMode';

/** ⌘/Ctrl with + or − magnifies the view and with 0 fits it. Returns whether it was handled. */
export function zoomShortcut(event: KeyboardEvent, canvas: StudioCanvas): boolean {
  if (!controlKey(event) || event.altKey) return false;
  switch (event.key) {
    case '+':
    case '=':
    case '-':
      zoomView(canvas, stepZoom(previewZoom[canvas].scale, event.key !== '-'));
      break;
    case '0':
      setZoom(canvas, ZoomMode.Fit);
      break;
    default:
      return false;
  }
  event.preventDefault();
  return true;
}
