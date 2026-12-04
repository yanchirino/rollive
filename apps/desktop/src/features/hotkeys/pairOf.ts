import type { FrontendAction } from '$src/shared/bindings/FrontendAction';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import type { ItemHotkey } from '$src/shared/bindings/ItemHotkey';
import type { SourceHotkey } from '$src/shared/bindings/SourceHotkey';

const FRONTEND_PAIRS: readonly [FrontendAction, FrontendAction][] = [
  ['startStreaming', 'stopStreaming'],
  ['startRecording', 'stopRecording'],
  ['pauseRecording', 'unpauseRecording'],
  ['startReplayBuffer', 'stopReplayBuffer'],
  ['startVirtualCamera', 'stopVirtualCamera'],
  ['enablePreview', 'disablePreview'],
  ['enableStudioMode', 'disableStudioMode'],
];
const SOURCE_PAIR: readonly [SourceHotkey, SourceHotkey] = ['mute', 'unmute'];
const ITEM_PAIR: readonly [ItemHotkey, ItemHotkey] = ['show', 'hide'];

function other<T>(pair: readonly [T, T], value: T): T | null {
  if (pair[0] === value) return pair[1];
  return pair[1] === value ? pair[0] : null;
}

/** The other half of a start/stop-style pair, which may share its combination on purpose. */
export function pairOf(target: HotkeyTarget): HotkeyTarget | null {
  switch (target.type) {
    case 'frontend': {
      const pair = FRONTEND_PAIRS.find((p) => p.includes(target.action));
      const action = pair && other(pair, target.action);
      return action ? { ...target, action } : null;
    }
    case 'source': {
      const action = other(SOURCE_PAIR, target.action);
      return action ? { ...target, action } : null;
    }
    case 'item':
      return { ...target, action: other(ITEM_PAIR, target.action) ?? target.action };
    default:
      return null;
  }
}
