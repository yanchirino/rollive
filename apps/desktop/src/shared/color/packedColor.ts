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
