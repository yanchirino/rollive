import { clamp } from '../math/clamp';

const GAP = 4;
const MARGIN = 8;

interface Size {
  width: number;
  height: number;
}

/** The edge of the anchor the popover lines up with. */
export type PopoverAlign = 'start' | 'end';

/** Below the anchor, or above when only that side has room, and always inside the viewport. */
export function popoverPosition(
  anchor: DOMRect,
  size: Size,
  align: PopoverAlign = 'end',
  viewport: Size,
): { left: number; top: number } {
  const left = align === 'end' ? anchor.right - size.width : anchor.left;
  const below = anchor.bottom + GAP;
  const above = anchor.top - GAP - size.height;
  const fits = below + size.height <= viewport.height - MARGIN;
  const inside = (value: number, length: number, limit: number) =>
    clamp(value, MARGIN, Math.max(MARGIN, limit - length - MARGIN));
  return {
    left: inside(left, size.width, viewport.width),
    top: inside(fits || above < MARGIN ? below : above, size.height, viewport.height),
  };
}
