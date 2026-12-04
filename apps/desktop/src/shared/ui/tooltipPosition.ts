import { TooltipPlacement } from './TooltipPlacement';

const GAP_SIDE = 12;
const GAP_BELOW = 8;
const MARGIN = 8;

export interface TooltipPosition {
  left: number;
  top: number;
  /** Distance from the tip's leading edge to the anchor's centre, where the arrow goes. */
  arrow: number;
  /** The side actually used: a side tip that would leave the viewport flips over. */
  placement: TooltipPlacement;
}

/** Places a `tip` box next to `anchor`, kept inside a `width`×`height` viewport. */
export function tooltipPosition(
  anchor: DOMRect,
  tip: { width: number; height: number },
  placement: TooltipPlacement,
  viewport: { width: number; height: number },
): TooltipPosition {
  const clamp = (value: number, size: number, limit: number) =>
    Math.max(MARGIN, Math.min(value, limit - size - MARGIN));
  const centerX = anchor.left + anchor.width / 2;
  const centerY = anchor.top + anchor.height / 2;
  if (placement === TooltipPlacement.Below) {
    const left = clamp(centerX - tip.width / 2, tip.width, viewport.width);
    return { left, top: anchor.bottom + GAP_BELOW, arrow: centerX - left, placement };
  }
  const leftOf = anchor.left - GAP_SIDE - tip.width;
  const rightOf = anchor.right + GAP_SIDE;
  const fitsLeft = leftOf >= MARGIN;
  const fitsRight = rightOf + tip.width <= viewport.width - MARGIN;
  const side =
    placement === TooltipPlacement.Left
      ? fitsLeft || !fitsRight
        ? TooltipPlacement.Left
        : TooltipPlacement.Right
      : fitsRight || !fitsLeft
        ? TooltipPlacement.Right
        : TooltipPlacement.Left;
  const top = clamp(centerY - tip.height / 2, tip.height, viewport.height);
  return {
    left: side === TooltipPlacement.Left ? leftOf : rightOf,
    top,
    arrow: centerY - top,
    placement: side,
  };
}
