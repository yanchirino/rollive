import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';

export const transition: HotkeyTarget = { type: 'frontend', action: 'transition' };
export const intro: HotkeyTarget = { type: 'scene', scene: 'intro' };
export const muteMusic: HotkeyTarget = { type: 'source', source: 'music', action: 'mute' };
export const start: HotkeyTarget = { type: 'frontend', action: 'startRecording' };
export const stop: HotkeyTarget = { type: 'frontend', action: 'stopRecording' };

/** Two actions on F1, a start/stop pair on one combination and an unbound quick transition. */
export const hotkeys: Hotkey[] = [
  { target: transition, bindings: ['Space', 'Enter'] },
  { target: intro, bindings: ['F1', 'CmdOrCtrl+1'] },
  { target: muteMusic, bindings: ['F1'] },
  { target: start, bindings: ['CmdOrCtrl+Shift+R'] },
  { target: stop, bindings: ['CmdOrCtrl+Shift+R'] },
  { target: { type: 'quickTransition', quick: 'q' }, bindings: [''] },
];
