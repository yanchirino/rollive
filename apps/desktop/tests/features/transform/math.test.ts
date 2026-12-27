import { boxTransform } from '$src/features/transform/boxTransform';
import type { Transform } from '$src/shared/bindings/Transform';
import { itemArea } from '$src/features/transform/itemArea';
import { outline } from '$src/features/transform/outline';
import { snapLines, snapOffset } from '$src/features/transform/snap';
import { spacingGuides } from '$src/features/transform/spacingGuides';

const canvas = { width: 1920, height: 1080 };
const boxed: Transform = { ...boxTransform(100, 100, 400, 200), bounds: 'stretch' };
const camera = { width: 1920, height: 1080 };
const native: Transform = {
  ...boxTransform(100, 100, 0, 0),
  bounds: 'none',
  scaleX: 0.25,
  scaleY: 0.25,
};

test('an item without a box measures its source times its scale', () => {
  expect(itemArea(native, camera)).toEqual({ x: 100, y: 100, width: 480, height: 270 });
  expect(itemArea(native, undefined).width).toBe(0);
  const cropped = { ...native, crop: { left: 960, top: 0, right: 0, bottom: 0 } };
  expect(itemArea(cropped, camera).width).toBe(240);
  expect(itemArea(boxed, camera)).toEqual({ x: 100, y: 100, width: 400, height: 200 });
});

test('the outline bounds the turned frame', () => {
  const turned = outline({ ...boxed, rotation: 90 }, camera);
  expect(turned.x).toBeCloseTo(-100);
  expect(turned.width).toBeCloseTo(200);
  expect(turned.height).toBeCloseTo(400);
});

test('snap lines include the canvas and other items', () => {
  expect(snapOffset({ x: 300, y: 300, width: 10, height: 10 }, snapLines(canvas), 10)).toEqual({
    dx: 0,
    dy: 0,
  });
  const lines = snapLines(canvas, [{ x: 700, y: 600, width: 200, height: 100 }]);
  expect(snapOffset({ x: 300, y: 0, width: 397, height: 10 }, lines, 10).dx).toBe(3);
});

test('spacing guides measure each side inside the canvas', () => {
  const guides = spacingGuides({ x: 512, y: 654, width: 600, height: 372 }, canvas);
  expect(guides.map((g) => g.length)).toEqual([654, 54, 512, 808]);
  expect(spacingGuides({ x: -10, y: 0, width: 1940, height: 1080 }, canvas)).toEqual([]);
});
