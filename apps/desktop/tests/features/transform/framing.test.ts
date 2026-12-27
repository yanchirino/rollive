import { boxTransform } from '$src/features/transform/boxTransform';
import { applyDrag } from '$src/features/transform/applyDrag';
import { frameCorners } from '$src/features/transform/frameCorners';
import { Handle } from '$src/features/transform/Handle';
import { itemArea } from '$src/features/transform/itemArea';
import { itemMatrix } from '$src/features/transform/itemMatrix';
import { moveItems } from '$src/features/transform/moveItems';
import { toScreen } from '$src/features/transform/toScreen';
import { unboxed } from '$src/features/transform/unboxed';
import { zoomAt } from '$src/features/transform/zoomAt';
import type { Point } from '$src/features/transform/Point';
import type { Transform } from '$src/shared/bindings/Transform';

const upright = { width: 1080, height: 1920 };
const camera = { width: 1920, height: 1080 };
const NO_CROP = { left: 0, top: 0, right: 0, bottom: 0 };
const cover = toScreen(boxTransform(0, 0, 0, 0), upright, 'fill');
const free: Transform = {
  ...boxTransform(120, -40, 0, 0),
  bounds: 'none',
  scaleX: 0.75,
  scaleY: 0.5,
};
const keys = { shift: false, control: true };

/** Source pixel shown at a canvas point, in `[0, 1]` across the whole source. */
function sourceAt(t: Transform, [x, y]: Point): Point {
  const { draw, content, uv } = itemMatrix(t, camera);
  const det = draw.a * draw.d - draw.b * draw.c;
  const [dx, dy] = [x - draw.tx, y - draw.ty];
  const u = (draw.d * dx - draw.c * dy) / det / content.width;
  const v = (draw.a * dy - draw.b * dx) / det / content.height;
  return [uv[0] + u * (uv[2] - uv[0]), uv[1] + v * (uv[3] - uv[1])];
}

function expectSameCorners(a: Transform, b: Transform) {
  const [before, after] = [frameCorners(a, camera), frameCorners(b, camera)];
  before.forEach(([x, y], n) => {
    expect(after[n]?.[0]).toBeCloseTo(x, 1);
    expect(after[n]?.[1]).toBeCloseTo(y, 1);
  });
}

test('filling the upright canvas shows the whole height and cuts nothing off the source', () => {
  expect(itemMatrix(cover, camera).uv).toEqual([0, 0, 1, 1]);
  const area = itemArea(cover, camera);
  expect(area.height).toBeCloseTo(1920);
  expect(area.width).toBeCloseTo((1920 * 1920) / 1080);
  expect(Math.abs(area.x + area.width / 2 - 540)).toBeLessThan(1);
});

test('moving a source larger than the canvas reveals its image instead of an empty band', () => {
  const [moved] = moveItems(
    [{ id: 'cam', transform: cover, source: camera }],
    330,
    0,
    true,
    upright,
    [],
  );
  const framed = moved?.transform ?? cover;
  expect(framed).not.toBe(cover);
  const { x, width } = itemArea(framed, camera);
  expect(x).toBeLessThan(0);
  expect(x + width).toBeGreaterThan(upright.width);
  expect(framed.crop).toEqual(NO_CROP);
});

test('resizing a source by its handles never crops it', () => {
  for (const handle of [Handle.NW, Handle.SE, Handle.E, Handle.N]) {
    const mode = { type: 'resize', handle } as const;
    const input = { dx: 200, dy: 90, pointer: [0, 0] as Point, ...keys };
    const sized = applyDrag(cover, mode, input, { canvas: upright, source: camera });
    expect(sized).toMatchObject({ bounds: 'none', crop: NO_CROP, cropToBounds: false });
    expect(sized.scaleX / sized.scaleY).toBeCloseTo(1, 2);
    expect(itemMatrix(sized, camera).uv).toEqual([0, 0, 1, 1]);
  }
});

test('Shift frees the proportions of a corner', () => {
  const input = { dx: 200, dy: 0, pointer: [0, 0] as Point, shift: true, control: true };
  const mode = { type: 'resize', handle: Handle.SE } as const;
  const sized = applyDrag(cover, mode, input, { canvas: upright, source: camera });
  expect(sized.scaleX).toBeGreaterThan(sized.scaleY);
});

test('leaving a box keeps the picture in place, whatever its type, turn and flips', () => {
  for (const bounds of [
    'fit',
    'fill',
    'stretch',
    'scaleToWidth',
    'scaleToHeight',
    'maxSize',
  ] as const) {
    for (const cropToBounds of [false, true]) {
      const boxed: Transform = {
        ...boxTransform(210, 90, 500, 640),
        bounds,
        cropToBounds,
        rotation: 30,
        flipX: true,
        posAlign: { x: 'center', y: 'end' },
        crop: { left: 100, top: 20, right: 0, bottom: 60 },
      };
      const loose = unboxed(boxed, camera);
      expect(loose.bounds).toBe('none');
      expectSameCorners(boxed, loose);
      const { uv } = itemMatrix(boxed, camera);
      itemMatrix(loose, camera).uv.forEach((side, n) => expect(side).toBeCloseTo(uv[n] ?? NaN, 3));
    }
  }
  expect(unboxed(free, camera)).toBe(free);
  expect(unboxed(cover, undefined)).toBe(cover);
});

test('zooming keeps the source point under the cursor fixed', () => {
  const turned = { ...free, rotation: 25, crop: { left: 200, top: 0, right: 10, bottom: 0 } };
  for (const start of [free, turned, cover]) {
    const cursor: Point = [333, 217];
    const before = sourceAt(start, cursor);
    for (const factor of [1.3, 0.4]) {
      const zoomed = zoomAt(start, camera, factor, cursor);
      const after = sourceAt(zoomed, cursor);
      expect(after[0]).toBeCloseTo(before[0], 2);
      expect(after[1]).toBeCloseTo(before[1], 2);
      expect(zoomed.crop).toEqual(start.crop);
    }
  }
});

test('zoom keeps the proportions, stops at its limits and scales a box of unknown content', () => {
  const twice = zoomAt(free, camera, 2, [0, 0]);
  expect(twice).toMatchObject({ x: 240, y: -80, scaleX: 1.5, scaleY: 1 });
  expect(zoomAt(free, camera, 1e9, [0, 0]).scaleX).toBeCloseTo(100);
  expect(zoomAt(free, camera, 0, [0, 0]).scaleY).toBeCloseTo(0.01);
  expect(zoomAt(boxTransform(10, 20, 300, 200), undefined, 2, [10, 20])).toMatchObject({
    x: 10,
    y: 20,
    width: 600,
    height: 400,
  });
});

test('the selection follows the picture, not the empty part of its box', () => {
  const letterboxed = boxTransform(0, 0, 1080, 1920);
  const area = itemArea(letterboxed, camera);
  expect(area.height).toBeCloseTo(607.5, 0);
  expect(area.y).toBeCloseTo((1920 - 607.5) / 2, 0);
  const cropped = { ...free, crop: { left: 960, top: 0, right: 0, bottom: 0 } };
  expect(itemArea(cropped, camera).width).toBe(720);
});
