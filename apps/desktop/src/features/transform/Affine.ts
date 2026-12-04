/** 2D affine map `(x, y) -> (a·x + c·y + tx, b·x + d·y + ty)` in canvas pixels, y down. */
export interface Affine {
  a: number;
  b: number;
  c: number;
  d: number;
  tx: number;
  ty: number;
}

export const IDENTITY: Affine = { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 };

export const scale = (x: number, y: number): Affine => ({ ...IDENTITY, a: x, d: y });

export const translate = (x: number, y: number): Affine => ({ ...IDENTITY, tx: x, ty: y });

/** Clockwise on screen, as y grows downwards. */
export function rotate(degrees: number): Affine {
  const radians = (degrees * Math.PI) / 180;
  const [sin, cos] = [Math.sin(radians), Math.cos(radians)];
  return { ...IDENTITY, a: cos, b: sin, c: -sin, d: cos };
}

/** `first`, then `next`. */
export function andThen(first: Affine, next: Affine): Affine {
  return {
    a: next.a * first.a + next.c * first.b,
    b: next.b * first.a + next.d * first.b,
    c: next.a * first.c + next.c * first.d,
    d: next.b * first.c + next.d * first.d,
    tx: next.a * first.tx + next.c * first.ty + next.tx,
    ty: next.b * first.tx + next.d * first.ty + next.ty,
  };
}

export function apply(m: Affine, [x, y]: readonly [number, number]): [number, number] {
  return [m.a * x + m.c * y + m.tx, m.b * x + m.d * y + m.ty];
}
