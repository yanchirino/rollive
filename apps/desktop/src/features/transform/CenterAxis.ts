export const CenterAxis = { Both: 'both', Vertical: 'vertical', Horizontal: 'horizontal' } as const;

export type CenterAxis = (typeof CenterAxis)[keyof typeof CenterAxis];
