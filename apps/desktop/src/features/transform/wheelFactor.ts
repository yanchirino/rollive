const LINE_PX = 16;
const WHEEL_RATE = 0.0015;
/** A trackpad pinch arrives as wheel events with Ctrl held and small deltas. */
const PINCH_RATE = 0.01;
const MAX_DELTA_PX = 200;

/** How much one wheel or pinch event scales by: above 1 scrolling up. */
export function wheelFactor(event: WheelEvent): number {
  const px = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? event.deltaY * LINE_PX : event.deltaY;
  const delta = Math.max(-MAX_DELTA_PX, Math.min(MAX_DELTA_PX, px));
  return Math.exp(-delta * (event.ctrlKey ? PINCH_RATE : WHEEL_RATE));
}
