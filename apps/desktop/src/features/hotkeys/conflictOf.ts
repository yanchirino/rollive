import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import { pairOf } from './pairOf';
import { sameTarget } from './sameTarget';

/** Another action that `hotkey` would also run, if any; its own pair half does not count. */
export function conflictOf(hotkey: Hotkey, all: readonly Hotkey[]): HotkeyTarget | null {
  const pair = pairOf(hotkey.target);
  const other = all.find(
    (h) =>
      !sameTarget(h.target, hotkey.target) &&
      !(pair && sameTarget(h.target, pair)) &&
      h.bindings.some((combo) => combo && hotkey.bindings.includes(combo)),
  );
  return other?.target ?? null;
}
