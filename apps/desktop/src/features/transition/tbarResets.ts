import { TBAR_SNAP, TBAR_STEPS } from './TBAR';

/** Whether letting go at `position` ends the transition, so the T-bar returns to its start. */
export function tbarResets(position: number): boolean {
  return position <= TBAR_SNAP || TBAR_STEPS - position <= TBAR_SNAP;
}
