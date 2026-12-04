import type { Align } from '$src/shared/bindings/Align';
import type { Alignment } from '$src/shared/bindings/Alignment';
import type { Transform } from '$src/shared/bindings/Transform';
import { IDENTITY, rotate, scale, andThen, translate, type Affine } from './Affine';
import type { Size } from './Size';

/** A crop that leaves fewer pixels than this keeps this many instead of flipping the picture. */
const OVERCROP_PIXELS = 2;
/** Overflow below this many canvas pixels is not worth cropping. */
const CROP_TOLERANCE = 0.1;
/** Bounds that may crop the source to the box. */
export const CROPPING_BOUNDS: readonly Transform['bounds'][] = [
  'fill',
  'scaleToWidth',
  'scaleToHeight',
];

/** How an item maps its source onto the canvas; mirrors the scene crate's `item_matrix`. */
export interface ItemMatrix {
  /** Maps the cropped picture, `[0, content.width] × [0, content.height]`, onto the canvas. */
  draw: Affine;
  /** Maps the unit square onto the item's frame: its box, or its scaled picture without one. */
  frame: Affine;
  content: Size;
  /** Part of the source the picture shows, `[u0, v0, u1, v1]`. */
  uv: [number, number, number, number];
}

interface Sides {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

type Pair = [number, number];

/** The picture laid out in its frame: frame size, origin offset, scale and box crop. */
interface Laid {
  box: Pair;
  origin: Pair;
  scale: Pair;
  extra: Sides;
}

const whole = (value: number) => Math.round(Math.max(0, value));
const pixels = (value: number) => Math.trunc(Math.max(0, value));
const remaining = (size: number, cropped: number) =>
  cropped > size ? OVERCROP_PIXELS : size - cropped;

/** Offset of the `align` anchor inside a `cx`×`cy` rectangle, halving with integer division. */
function alignment(align: Alignment, cx: number, cy: number): Pair {
  const offset = (a: Align, size: number) =>
    a === 'start' ? 0 : a === 'end' ? size : Math.trunc(size / 2);
  return [offset(align.x, Math.trunc(cx)), offset(align.y, Math.trunc(cy))];
}

/** Scales the picture into the box by its type; returns the box size, the origin it adds and
 * what cropping to the box removes, in source pixels and as if unflipped. */
function boundsData(t: Transform, cropped: Size, itemScale: Pair): Laid {
  const [bx, by] = [t.width, t.height];
  let [sx, sy] = itemScale;
  let width = cropped.width * sx;
  let height = cropped.height * sy;
  let kind = t.bounds;
  if (kind === 'maxSize' && (width > bx || height > by)) kind = 'fit';
  if (kind === 'fit' || kind === 'fill') {
    let useWidth = bx / by < width / height;
    if (t.bounds === 'fill') useWidth = !useWidth;
    const mul = useWidth ? bx / width : by / height;
    [sx, sy] = [sx * mul, sy * mul];
  } else if (kind === 'scaleToWidth') {
    [sx, sy] = [(sx * bx) / width, (sy * bx) / width];
  } else if (kind === 'scaleToHeight') {
    [sx, sy] = [(sx * by) / height, (sy * by) / height];
  } else if (kind === 'stretch') {
    [sx, sy] = [bx / cropped.width, by / cropped.height];
  }
  width = cropped.width * sx;
  height = cropped.height * sy;
  const widthDiff = bx - width;
  const heightDiff = by - height;
  const origin = alignment(t.boundsAlign, -widthDiff, -heightDiff);
  const extra: Sides = { left: 0, top: 0, right: 0, bottom: 0 };
  const crops = t.cropToBounds && CROPPING_BOUNDS.includes(t.bounds);
  if (crops && (widthDiff < -CROP_TOLERANCE || heightDiff < -CROP_TOLERANCE)) {
    const cropWidth = widthDiff < -CROP_TOLERANCE;
    const [diff, axisScale, align] = cropWidth
      ? [widthDiff, sx, t.boundsAlign.x]
      : [heightDiff, sy, t.boundsAlign.y];
    const overdraw = Math.abs(diff / axisScale);
    const before = align === 'start' ? 0 : align === 'end' ? overdraw : overdraw / 2;
    const [start, end] = [whole(before), whole(overdraw - before)];
    if (cropWidth) {
      [extra.left, extra.right] = [start, end];
      origin[0] = 0;
    } else {
      [extra.top, extra.bottom] = [start, end];
      origin[1] = 0;
    }
  }
  return { box: [pixels(bx), pixels(by)], origin, scale: [sx, sy], extra };
}

/** Lays `t` out for a source of `size` pixels: crop, box type and alignment, then scale, the
 * anchor at `posAlign`, rotation around it and position. Flips mirror the picture in place. */
export function itemMatrix(t: Transform, size: Size): ItemMatrix {
  const crop: Sides = {
    left: whole(t.crop.left),
    top: whole(t.crop.top),
    right: whole(t.crop.right),
    bottom: whole(t.crop.bottom),
  };
  const cropped = {
    width: remaining(size.width, crop.left + crop.right),
    height: remaining(size.height, crop.top + crop.bottom),
  };
  const itemScale: Pair = [Math.abs(t.scaleX), Math.abs(t.scaleY)];
  const laid: Laid =
    t.bounds === 'none'
      ? {
          box: [pixels(cropped.width * itemScale[0]), pixels(cropped.height * itemScale[1])],
          origin: [0, 0],
          scale: itemScale,
          extra: { left: 0, top: 0, right: 0, bottom: 0 },
        }
      : boundsData(t, cropped, itemScale);
  const extra = { ...laid.extra };
  if (t.flipX) [extra.left, extra.right] = [extra.right, extra.left];
  if (t.flipY) [extra.top, extra.bottom] = [extra.bottom, extra.top];
  const anchor = alignment(t.posAlign, laid.box[0], laid.box[1]);
  const origin: Pair = [laid.origin[0] + anchor[0], laid.origin[1] + anchor[1]];
  const left = crop.left + extra.left;
  const top = crop.top + extra.top;
  const content = {
    width: remaining(size.width, left + crop.right + extra.right),
    height: remaining(size.height, top + crop.bottom + extra.bottom),
  };
  const mirror: Affine = {
    ...IDENTITY,
    a: t.flipX ? -1 : 1,
    d: t.flipY ? -1 : 1,
    tx: t.flipX ? content.width : 0,
    ty: t.flipY ? content.height : 0,
  };
  const place = (sx: number, sy: number, ox: number, oy: number) =>
    [scale(sx, sy), translate(-ox, -oy), rotate(t.rotation), translate(t.x, t.y)].reduce(andThen);
  const frameSize: Pair =
    t.bounds === 'none'
      ? [cropped.width * laid.scale[0], cropped.height * laid.scale[1]]
      : [t.width, t.height];
  const frameOrigin = alignment(t.posAlign, frameSize[0], frameSize[1]);
  const [w, h] = [Math.max(1, size.width), Math.max(1, size.height)];
  return {
    draw: andThen(mirror, place(laid.scale[0], laid.scale[1], origin[0], origin[1])),
    frame: place(frameSize[0], frameSize[1], frameOrigin[0], frameOrigin[1]),
    content,
    uv: [left / w, top / h, (left + content.width) / w, (top + content.height) / h],
  };
}
