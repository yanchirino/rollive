const OPAQUE = 0xff;
const HEX_COLOR = /^#([0-9a-f]{6})$/i;

/** Reads a `#rrggbb` design token as packed 0xRRGGBBAA. */
export function cssColor(token: string, root: HTMLElement = document.documentElement): number {
  const value = getComputedStyle(root).getPropertyValue(token).trim();
  const hex = HEX_COLOR.exec(value)?.[1];
  if (!hex) throw new Error(`token ${token} is not a #rrggbb colour`);
  return ((parseInt(hex, 16) << 8) | OPAQUE) >>> 0;
}
