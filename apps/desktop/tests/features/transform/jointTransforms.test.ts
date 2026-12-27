import { boxTransform } from '$src/features/transform/boxTransform';
import { CenterAxis } from '$src/features/transform/CenterAxis';
import { centerItems } from '$src/features/transform/centerItems';
import { FlipAxis } from '$src/features/transform/FlipAxis';
import { flipItem } from '$src/features/transform/flipItem';
import { moveItems } from '$src/features/transform/moveItems';
import { nudge } from '$src/features/transform/nudge';
import { outline } from '$src/features/transform/outline';
import { rotateBy } from '$src/features/transform/rotateBy';
import { touchesArea } from '$src/features/transform/touchesArea';
import { frameCorners } from '$src/features/transform/frameCorners';

const canvas = { width: 1920, height: 1080 };
const camera = { width: 1920, height: 1080 };
const stretched = (...area: Parameters<typeof boxTransform>) => ({
  ...boxTransform(...area),
  bounds: 'stretch' as const,
});
const boxed = stretched(100, 100, 400, 200);
const moved = (id: string, transform = boxed) => ({ id, transform, source: camera });

test('moving snaps the bounds of all moved items unless control is held', () => {
  const one = [moved('a')];
  expect(moveItems(one, -95, 0, false, canvas, [])[0]?.transform.x).toBe(0);
  expect(moveItems(one, -95, 0, true, canvas, [])[0]?.transform.x).toBe(5);
  const neighbour = { x: 700, y: 600, width: 200, height: 100 };
  expect(moveItems(one, 197, 0, false, canvas, [neighbour])[0]?.transform.x).toBe(300);
  const pair = [moved('a'), moved('b', stretched(1000, 100, 400, 200))];
  const both = moveItems(pair, 0, 0, false, canvas, []);
  expect(both.map((m) => m.transform.x)).toEqual([100, 1000]);
  const right = moveItems(pair, 515, 0, false, canvas, []);
  expect(right.map((m) => m.transform.x)).toEqual([620, 1520]);
  expect(moveItems([moved('a')], -600, -400, false, canvas, [])[0]?.transform).toMatchObject({
    x: -500,
    y: -300,
  });
});

test('rotating by a quarter turn keeps the outline top-left corner', () => {
  const turned = { ...boxed, rotation: 30 };
  const before = outline(turned, camera);
  const after = rotateBy(turned, camera, 90);
  expect(after.rotation).toBe(120);
  const now = outline(after, camera);
  expect(now.x).toBeCloseTo(before.x);
  expect(now.y).toBeCloseTo(before.y);
  expect(rotateBy({ ...boxed, rotation: 300 }, camera, 90).rotation).toBe(30);
  expect(rotateBy({ ...boxed, rotation: -300 }, camera, -90).rotation).toBe(-30);
});

test('flipping mirrors the picture in place', () => {
  expect(flipItem(boxed, FlipAxis.Horizontal)).toMatchObject({ flipX: true, x: 100 });
  expect(flipItem(boxed, FlipAxis.Vertical)).toMatchObject({ flipY: true, y: 100 });
});

test('centring moves the items together onto the canvas centre', () => {
  const pair = [moved('a'), moved('b', stretched(600, 300, 100, 100))];
  const both = centerItems(pair, canvas, CenterAxis.Both);
  expect(both.map((m) => [m.transform.x, m.transform.y])).toEqual([
    [660, 390],
    [1160, 590],
  ]);
  const vertical = centerItems(pair, canvas, CenterAxis.Vertical);
  expect(vertical.map((m) => [m.transform.x, m.transform.y])).toEqual([
    [100, 390],
    [600, 590],
  ]);
  const horizontal = centerItems(pair, canvas, CenterAxis.Horizontal);
  expect(horizontal.map((m) => m.transform.y)).toEqual([100, 300]);
  const empty = { id: 'c', transform: { ...boxed, bounds: 'none' as const }, source: undefined };
  expect(centerItems([empty], canvas, CenterAxis.Both)).toEqual([]);
});

test('a turned frame touches a rectangle only where it really overlaps', () => {
  const diamond = frameCorners(
    { ...stretched(500, 500, 100, 100), posAlign: { x: 'center', y: 'center' }, rotation: 45 },
    camera,
  );
  expect(touchesArea(diamond, { x: 440, y: 440, width: 15, height: 15 })).toBe(false);
  expect(touchesArea(diamond, { x: 495, y: 420, width: 10, height: 15 })).toBe(true);
  expect(touchesArea(diamond, { x: 0, y: 0, width: 1000, height: 1000 })).toBe(true);
});

test('arrows nudge one pixel and ten with Shift; other keys do nothing', () => {
  expect(nudge({ key: 'ArrowLeft', shiftKey: false })).toEqual([-1, 0]);
  expect(nudge({ key: 'ArrowDown', shiftKey: true })).toEqual([0, 10]);
  expect(nudge({ key: 'a', shiftKey: false })).toBeNull();
});
