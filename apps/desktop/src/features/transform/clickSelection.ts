import type { SceneItemId } from '$src/shared/bindings/SceneItemId';

/** What a plain click on `item` leaves selected: only it, or nothing if it already was. */
export function clickSelection(selected: readonly SceneItemId[], item: SceneItemId): SceneItemId[] {
  return selected.length === 1 && selected[0] === item ? [] : [item];
}
