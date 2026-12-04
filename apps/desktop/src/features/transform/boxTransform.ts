import type { Transform } from '$src/shared/bindings/Transform';

const NO_CROP = { left: 0, top: 0, right: 0, bottom: 0 };

/** Mirrors `Transform::fill`: a box from its top-left corner fitting its source, centred. */
export function boxTransform(x: number, y: number, width: number, height: number): Transform {
  return {
    x,
    y,
    width,
    height,
    rotation: 0,
    crop: NO_CROP,
    bounds: 'fit',
    posAlign: { x: 'start', y: 'start' },
    boundsAlign: { x: 'center', y: 'center' },
    cropToBounds: false,
    flipX: false,
    flipY: false,
    scaleX: 1,
    scaleY: 1,
    pending: null,
  };
}
