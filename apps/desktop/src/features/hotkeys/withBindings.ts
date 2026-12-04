import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import type { KeyCombo } from '$src/shared/bindings/KeyCombo';
import { sameTarget } from './sameTarget';

/** `hotkeys` with `target` bound to `bindings`; an action left without any is dropped. */
export function withBindings(
  hotkeys: readonly Hotkey[],
  target: HotkeyTarget,
  bindings: readonly KeyCombo[],
): Hotkey[] {
  const rest = hotkeys.filter((h) => !sameTarget(h.target, target));
  if (bindings.length === 0) return rest;
  const edited = { target, bindings: [...new Set(bindings)] };
  const at = hotkeys.findIndex((h) => sameTarget(h.target, target));
  return at === -1 ? [...rest, edited] : hotkeys.map((h, i) => (i === at ? edited : h));
}
