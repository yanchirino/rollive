/** A new colour source: opaque light grey at 1920×1080. */
export const COLOR_SOURCE_DEFAULTS = { rgba: 0xd1d1d1ff, width: 1920, height: 1080 } as const;

/** Bounds of a colour source's width and height. */
export const COLOR_SIZE = { min: 1, max: 4096 } as const;
