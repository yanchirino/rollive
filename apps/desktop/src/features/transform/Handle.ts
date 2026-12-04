import type { Side } from './Side';

export const Handle = {
  N: 'n',
  S: 's',
  E: 'e',
  W: 'w',
  NE: 'ne',
  NW: 'nw',
  SE: 'se',
  SW: 'sw',
} as const;

export type Handle = (typeof Handle)[keyof typeof Handle];

export const handles: readonly Handle[] = Object.values(Handle);

/** Whether dragging `handle` moves the `side` edge. */
export function hasSide(handle: Handle, side: Side): boolean {
  return handle.includes(side);
}
