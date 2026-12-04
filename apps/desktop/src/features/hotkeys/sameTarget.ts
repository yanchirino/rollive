import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';

/** A stable key naming `target`, for lists and comparisons. */
export function targetKey(target: HotkeyTarget): string {
  return JSON.stringify(target, Object.keys(target).sort());
}

export const sameTarget = (a: HotkeyTarget, b: HotkeyTarget) => targetKey(a) === targetKey(b);
