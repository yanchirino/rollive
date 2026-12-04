import { itemArea } from '$src/features/transform/itemArea';
import { boxTransform } from '$src/features/transform/boxTransform';
import { outsideParts } from '$src/features/transform/outsideParts';

const canvas = { width: 1920, height: 1080 };
const at = (x: number, y: number, w: number, h: number) => {
  const t = boxTransform(x, y, w, h);
  return [t, itemArea(t, undefined), canvas] as const;
};

test('a box inside the canvas has nothing outside', () => {
  expect(outsideParts(...at(100, 100, 400, 300))).toEqual([]);
});

test('a box past the left and bottom edges yields the bands outside', () => {
  expect(outsideParts(...at(-200, 900, 600, 400))).toEqual([
    { x: -200, y: 1080, width: 600, height: 220 },
    { x: -200, y: 900, width: 200, height: 180 },
  ]);
});

test('a box past the top and right edges and a rotated box', () => {
  expect(outsideParts(...at(1800, -100, 300, 300))).toEqual([
    { x: 1800, y: -100, width: 300, height: 100 },
    { x: 1920, y: 0, width: 180, height: 200 },
  ]);
  const tilted = { ...boxTransform(-100, 0, 300, 300), rotation: 10 };
  expect(outsideParts(tilted, itemArea(tilted, undefined), canvas)).toEqual([]);
});
