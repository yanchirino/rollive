import type { TransitionKind } from '$src/shared/bindings/TransitionKind';

/** Cut is instant and a stinger lasts as long as its clip; the rest take a duration. */
export function hasDuration(kind: TransitionKind['type']): boolean {
  return kind !== 'cut' && kind !== 'stinger';
}
