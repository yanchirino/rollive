import type { KeyColor } from '$src/shared/bindings/KeyColor';

const NAMED: Record<Exclude<KeyColor, { custom: number }>, number> = {
  green: 0x00ff00ff,
  blue: 0x0000ffff,
  red: 0xff0000ff,
  magenta: 0xff00ffff,
};

/** Packed `0xRRGGBBAA` of a key colour, for the colour picker. */
export function packedKeyColor(color: KeyColor): number {
  return typeof color === 'string' ? NAMED[color] : color.custom;
}
