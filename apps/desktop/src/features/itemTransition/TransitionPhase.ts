export const TransitionPhase = { Show: 'show', Hide: 'hide' } as const;

export type TransitionPhase = (typeof TransitionPhase)[keyof typeof TransitionPhase];
