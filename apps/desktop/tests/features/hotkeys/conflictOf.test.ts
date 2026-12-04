import { conflictOf } from '$src/features/hotkeys/conflictOf';
import type { Hotkey } from '$src/shared/bindings/Hotkey';
import { at } from '$tests/support/at';
import { hotkeys, muteMusic } from '$tests/features/hotkeys/sampleHotkeys';

test('a combination shared with another action is a conflict', () => {
  expect(conflictOf(at(hotkeys, 0), hotkeys)).toBeNull();
  expect(conflictOf(at(hotkeys, 1), hotkeys)).toEqual(muteMusic);
});

test('start and stop halves may share a combination', () => {
  const pair: Hotkey[] = [
    { target: { type: 'frontend', action: 'startStreaming' }, bindings: ['F1'] },
    { target: { type: 'frontend', action: 'stopStreaming' }, bindings: ['F1'] },
  ];
  expect(conflictOf(at(pair, 0), pair)).toBeNull();
});
