import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import type { KeyCombo } from '$src/shared/bindings/KeyCombo';

/** Every target `combo` runs: a combination shared by several actions runs them all. */
export function targetsFor(combo: KeyCombo, hotkeys: readonly Hotkey[]): HotkeyTarget[] {
  return hotkeys.filter((h) => h.bindings.includes(combo)).map((h) => h.target);
}

/** Each combination in use, once. */
export function combosOf(hotkeys: readonly Hotkey[]): KeyCombo[] {
  return [...new Set(hotkeys.flatMap((h) => h.bindings).filter((combo) => combo))];
}
