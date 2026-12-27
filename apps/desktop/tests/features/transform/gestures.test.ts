import { boxTransform } from '$src/features/transform/boxTransform';
import type { Transform } from '$src/shared/bindings/Transform';
import { applyDrag, type DragInput } from '$src/features/transform/applyDrag';
import { cropEdge } from '$src/features/transform/cropEdge';
import { Handle } from '$src/features/transform/Handle';
import { resize } from '$src/features/transform/resize';
import { rotateTo } from '$src/features/transform/rotateTo';

const canvas = { width: 1920, height: 1080 };
const camera = { width: 1920, height: 1080 };
const boxed: Transform = { ...boxTransform(100, 100, 400, 200), bounds: 'stretch' };
const native: Transform = {
  ...boxTransform(100, 100, 0, 0),
  bounds: 'none',
  scaleX: 0.25,
  scaleY: 0.25,
};
const free = { shift: false, control: false };
const shift = { shift: true, control: false };
const context = { canvas, source: camera };
const input = (dx: number, dy: number, keys: Partial<DragInput> = {}): DragInput => ({
  dx,
  dy,
  pointer: [0, 0],
  ...free,
  ...keys,
});
const degrees = (d: number): [number, number] => {
  const r = (d * Math.PI) / 180;
  return [300 + 100 * Math.sin(r), 200 - 100 * Math.cos(r)];
};

test('rotation turns around the frame centre and moves the anchor with it', () => {
  expect(rotateTo(boxed, camera, [300, 0], free).rotation).toBeCloseTo(0);
  expect(rotateTo(boxed, camera, [600, 200], free).rotation).toBeCloseTo(90);
  const shifted = rotateTo(boxed, camera, [0, 220], { shift: true, control: false });
  expect(shifted.rotation).toBe(270);
  expect(shifted.x).toBeCloseTo(200);
  expect(shifted.y).toBeCloseTo(400);
});

test('rotation sticks to 45° steps and the starting angle unless control is held', () => {
  expect(rotateTo(boxed, camera, degrees(43), free).rotation).toBe(45);
  expect(
    rotateTo(boxed, camera, degrees(43), { shift: false, control: true }).rotation,
  ).toBeCloseTo(43);
  const centred = {
    ...boxed,
    x: 300,
    y: 200,
    rotation: 30,
    posAlign: { x: 'center', y: 'center' } as const,
  };
  expect(rotateTo(centred, camera, degrees(33), free)).toMatchObject({ rotation: 30, x: 300 });
  expect(rotateTo(boxed, camera, degrees(20), { shift: true, control: false }).rotation).toBe(15);
});

test('without a box a side handle scales both ways keeping the source aspect; Shift stretches', () => {
  const kept = resize(native, Handle.E, [120, 0], free, canvas, camera);
  expect(kept).toMatchObject({ x: 100, y: 100, scaleX: 0.3125 });
  expect(kept.scaleY).toBeCloseTo(338 / 1080);
  const stretched = resize(native, Handle.E, [120, 0], { ...free, shift: true }, canvas, camera);
  expect(stretched).toMatchObject({ scaleX: 0.3125, scaleY: 0.25 });
  expect(resize(native, Handle.E, [120, 0], free, canvas, undefined)).toBe(native);
});

test('a box keeps its proportions; Shift moves its handles freely', () => {
  expect(resize(boxed, Handle.E, [100, 0], shift, canvas, camera)).toMatchObject({
    x: 100,
    width: 500,
    height: 200,
  });
  const kept = resize(boxed, Handle.SE, [200, 0], free, canvas, camera);
  expect(kept).toMatchObject({ width: 600, height: 300 });
  expect(resize(boxed, Handle.NW, [50, 20], shift, canvas, camera)).toMatchObject({
    x: 150,
    y: 120,
    width: 350,
    height: 180,
  });
  expect(resize(boxed, Handle.W, [1000, 0], free, canvas, camera)).toMatchObject({ width: 600 });
  const tall = resize(boxed, Handle.N, [0, -100], free, canvas, camera);
  expect(tall).toMatchObject({ height: 300, width: 600 });
});

test('a turned item resizes along its own axes with the opposite side fixed', () => {
  const turned = { ...boxed, x: 500, y: 100, rotation: 90 };
  const longer = resize(turned, Handle.E, [0, 100], shift, canvas, camera);
  expect(longer.width).toBeCloseTo(500);
  expect(longer).toMatchObject({ x: 500, y: 100, height: 200 });
});

test('resizing snaps the dragged edge to the canvas unless control is held', () => {
  const toEdge = applyDrag(boxed, { type: 'resize', handle: Handle.E }, input(1415, 0), context);
  expect(toEdge.x + toEdge.scaleX * camera.width).toBeCloseTo(1920, 0);
  const loose = applyDrag(
    boxed,
    { type: 'resize', handle: Handle.E },
    input(1415, 0, { control: true }),
    context,
  );
  expect(loose.scaleX * camera.width).toBeCloseTo(1815, 0);
});

test('alt-cropping an item without a box keeps what remains still', () => {
  const left = applyDrag(native, { type: 'crop', handle: Handle.W }, input(48, 0), context);
  expect(left.crop.left).toBe(192);
  expect(left).toMatchObject({ x: 148, y: 100 });
  const whole = { ...native, scaleX: 1, scaleY: 1 };
  expect(cropEdge(whole, Handle.W, [100, 0], camera)).toMatchObject({
    x: 200,
    crop: { left: 100 },
  });
  const right = cropEdge(whole, Handle.SE, [-50, -30], camera);
  expect(right).toMatchObject({ x: 100, y: 100, crop: { right: 50, bottom: 30 } });
  expect(cropEdge(native, Handle.W, [10, 0], undefined)).toBe(native);
});

test('cropping a box keeps it in place and always leaves two pixels', () => {
  expect(cropEdge(boxed, Handle.E, [-40, 0], undefined).crop.right).toBe(40);
  expect(cropEdge(boxed, Handle.N, [0, 500], undefined).crop.top).toBe(198);
  expect(cropEdge(boxed, Handle.S, [0, 10], undefined).crop.bottom).toBe(0);
  const cropped = applyDrag(boxed, { type: 'crop', handle: Handle.SE }, input(-10, -10), {
    ...context,
    source: undefined,
  });
  expect(cropped).toMatchObject({ x: 100, y: 100, crop: { right: 10, bottom: 10 } });
  const centred = { ...native, posAlign: { x: 'center', y: 'center' } as const };
  expect(cropEdge(centred, Handle.W, [48, 0], camera)).toMatchObject({ x: 100 });
  const anchoredRight = { ...native, posAlign: { x: 'end', y: 'end' } as const };
  expect(cropEdge(anchoredRight, Handle.E, [-48, 0], camera)).toMatchObject({ x: 52 });
});

test('the rotate handle drives rotation through applyDrag', () => {
  const drag = applyDrag(
    boxed,
    { type: 'rotate' },
    { ...input(0, 0), pointer: [300, 400] },
    context,
  );
  expect(drag.rotation).toBeCloseTo(180);
});
