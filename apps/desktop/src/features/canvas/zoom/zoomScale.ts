import { PERCENT } from '$src/shared/units/units';
import type { Size } from '../../transform/Size';
import type { ZoomChoice } from './ZoomChoice';
import { ZoomMode } from './ZoomMode';

/** Device pixels per canvas pixel, or `null` when the preview fits its space. */
export function zoomScale(choice: ZoomChoice, canvas: Size, output: Size): number | null {
  if (choice === ZoomMode.Fit) return null;
  if (choice === ZoomMode.Canvas) return 1;
  if (choice === ZoomMode.Output) return output.width / canvas.width;
  return choice / PERCENT;
}
