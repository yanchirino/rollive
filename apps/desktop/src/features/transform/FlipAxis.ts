export const FlipAxis = { Horizontal: 'horizontal', Vertical: 'vertical' } as const;

export type FlipAxis = (typeof FlipAxis)[keyof typeof FlipAxis];
