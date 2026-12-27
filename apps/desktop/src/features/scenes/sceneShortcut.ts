import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { SceneId } from '$src/shared/bindings/SceneId';
import { keyCaps } from '../hotkeys/accelerator';

/** The first key combination that switches to `scene`, if it has one. */
export function sceneShortcut(hotkeys: readonly Hotkey[], scene: SceneId): string | null {
  const hotkey = hotkeys.find((h) => h.target.type === 'scene' && h.target.scene === scene);
  const combo = hotkey?.bindings[0];
  return combo ? keyCaps(combo).join('') : null;
}
