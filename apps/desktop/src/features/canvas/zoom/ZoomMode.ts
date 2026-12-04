export const ZoomMode = { Fit: 'fit', Canvas: 'canvas', Output: 'output' } as const;

export type ZoomMode = (typeof ZoomMode)[keyof typeof ZoomMode];
