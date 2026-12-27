import { boxTransform } from '$src/features/transform/boxTransform';
import { changeBounds } from '$src/features/transform/changeBounds';
import { resetTransform } from '$src/features/transform/resetTransform';
import { toScreen } from '$src/features/transform/toScreen';
import type { Transform } from '$src/shared/bindings/Transform';

const canvas = { width: 1920, height: 1080 };
const camera = { width: 1280, height: 960 };
const boxed = boxTransform(10, 20, 400, 300);
const free: Transform = { ...boxed, bounds: 'none', scaleX: 0.5, scaleY: 0.5 };

test('fit, fill and stretch give a canvas box from the origin, unturned and unscaled', () => {
  const turned: Transform = {
    ...free,
    x: 300,
    rotation: 20,
    posAlign: { x: 'center', y: 'end' },
    boundsAlign: { x: 'start', y: 'start' },
    cropToBounds: true,
    crop: { left: 4, top: 0, right: 0, bottom: 0 },
  };
  const screenBox = {
    x: 0,
    y: 0,
    width: 1920,
    height: 1080,
    rotation: 0,
    scaleX: 1,
    scaleY: 1,
    posAlign: { x: 'start', y: 'start' },
    boundsAlign: { x: 'center', y: 'center' },
    cropToBounds: false,
    crop: turned.crop,
  };
  expect(toScreen(turned, canvas, 'fill')).toMatchObject({ ...screenBox, bounds: 'fill' });
  expect(toScreen(turned, canvas, 'fit')).toMatchObject({ ...screenBox, bounds: 'fit' });
  expect(toScreen(turned, canvas, 'stretch')).toMatchObject({ ...screenBox, bounds: 'stretch' });
});

test('reset leaves the item at its native size at the origin', () => {
  expect(resetTransform()).toEqual({
    ...boxTransform(0, 0, 0, 0),
    bounds: 'none',
  });
  expect(resetTransform()).toMatchObject({
    x: 0,
    y: 0,
    scaleX: 1,
    rotation: 0,
    bounds: 'none',
    posAlign: { x: 'start', y: 'start' },
    boundsAlign: { x: 'center', y: 'center' },
    cropToBounds: false,
    crop: { left: 0, top: 0, right: 0, bottom: 0 },
  });
});

test('changing the box type keeps the item where it is', () => {
  expect(changeBounds(free, 'fill', camera)).toMatchObject({
    bounds: 'fill',
    width: 640,
    height: 480,
  });
  expect(changeBounds(boxed, 'none', camera)).toMatchObject({
    bounds: 'none',
    scaleX: 0.3125,
    scaleY: 0.3125,
  });
  expect(changeBounds(boxed, 'maxSize', camera)).toMatchObject({ bounds: 'maxSize', width: 400 });
  expect(changeBounds(boxed, 'none', undefined)).toMatchObject({ bounds: 'none', scaleX: 1 });
});
