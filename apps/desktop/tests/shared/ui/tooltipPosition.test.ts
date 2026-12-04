import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
import { tooltipPosition } from '$src/shared/ui/tooltipPosition';

const viewport = { width: 400, height: 300 };
const tip = { width: 200, height: 40 };
const anchor = (left: number, top: number) => new DOMRect(left, top, 12, 12);

test('a tip below an icon near the right edge stays inside and points at the icon', () => {
  const position = tooltipPosition(anchor(380, 100), tip, TooltipPlacement.Below, viewport);
  expect(position).toEqual({
    left: 192,
    top: 120,
    arrow: 194,
    placement: TooltipPlacement.Below,
  });
});

test('side tips stay inside vertically and point at the anchor centre', () => {
  expect(tooltipPosition(anchor(10, 0), tip, TooltipPlacement.Right, viewport)).toEqual({
    left: 34,
    top: 8,
    arrow: -2,
    placement: TooltipPlacement.Right,
  });
  expect(tooltipPosition(anchor(300, 100), tip, TooltipPlacement.Left, viewport)).toEqual({
    left: 88,
    top: 86,
    arrow: 20,
    placement: TooltipPlacement.Left,
  });
});

test('a side tip that would leave the viewport flips to the other side', () => {
  expect(tooltipPosition(anchor(300, 100), tip, TooltipPlacement.Right, viewport)).toMatchObject({
    left: 88,
    placement: TooltipPlacement.Left,
  });
  expect(tooltipPosition(anchor(10, 100), tip, TooltipPlacement.Left, viewport)).toMatchObject({
    left: 34,
    placement: TooltipPlacement.Right,
  });
});
