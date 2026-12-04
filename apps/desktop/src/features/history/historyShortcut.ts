import { controlKey } from '$src/shared/platform/controlKey';
import { redo, undo } from '../setups/setupStore.svelte';

const UNDO_KEY = 'z';

/** ⌘Z / Ctrl+Z undoes, adding Shift redoes. Returns whether the key was handled. */
export function historyShortcut(event: KeyboardEvent): boolean {
  if (!controlKey(event) || event.key.toLowerCase() !== UNDO_KEY) return false;
  event.preventDefault();
  void (event.shiftKey ? redo() : undo());
  return true;
}
