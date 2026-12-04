import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { QuickTransitionId } from '$src/shared/bindings/QuickTransitionId';
import { keyCaps } from '../hotkeys/accelerator';

/** Key caps of the first combination that runs quick transition `id`, if any. */
export function quickHotkey(hotkeys: readonly Hotkey[], id: QuickTransitionId): string[] {
  const hotkey = hotkeys.find((h) => h.target.type === 'quickTransition' && h.target.quick === id);
  const first = hotkey?.bindings[0];
  return first ? keyCaps(first) : [];
}
