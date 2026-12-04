import { combosOf, targetsFor } from '$src/features/hotkeys/targetsFor';
import { hotkeys, intro, muteMusic, transition } from '$tests/features/hotkeys/sampleHotkeys';

test('one combination runs every action bound to it', () => {
  expect(targetsFor('F1', hotkeys)).toEqual([intro, muteMusic]);
  expect(targetsFor('Enter', hotkeys)).toEqual([transition]);
  expect(combosOf(hotkeys)).toEqual(['Space', 'Enter', 'F1', 'CmdOrCtrl+1', 'CmdOrCtrl+Shift+R']);
});
