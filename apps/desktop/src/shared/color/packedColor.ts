const OPAQUE = 0xff;
const BYTE = 8;
const HEX_DIGITS = 6;

/** `#rrggbb` of a packed `0xRRGGBBAA` colour. */
export function hexOf(rgba: number): string {
  return `#${(rgba >>> BYTE).toString(16).padStart(HEX_DIGITS, '0')}`;
}

/** Packed opaque `0xRRGGBBAA` of a `#rrggbb` colour. */
export function packedOf(hex: string): number {
  return ((parseInt(hex.slice(1), 16) << BYTE) | OPAQUE) >>> 0;
}

const ALPHA_MASK = 0xff;
const PERCENT = 100;

/** Opacity of a packed colour in whole percent. */
export function opacityOf(rgba: number): number {
  return Math.round(((rgba & ALPHA_MASK) / ALPHA_MASK) * PERCENT);
}

/** `rgba` with its opacity set to `percent`. */
export function withOpacity(rgba: number, percent: number): number {
  return ((rgba & ~ALPHA_MASK) | Math.round((percent / PERCENT) * ALPHA_MASK)) >>> 0;
}
