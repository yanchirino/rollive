import type { Point } from './Point';

const STEP = 1;
const SHIFT_STEP = 10;
const ARROWS: Record<string, Point> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

/** Canvas pixels an arrow key moves the selection: one, or ten with Shift. */
export function nudge(event: Pick<KeyboardEvent, 'key' | 'shiftKey'>): Point | null {
  const direction = ARROWS[event.key];
  if (!direction) return null;
  const step = event.shiftKey ? SHIFT_STEP : STEP;
  return [direction[0] * step, direction[1] * step];
}
