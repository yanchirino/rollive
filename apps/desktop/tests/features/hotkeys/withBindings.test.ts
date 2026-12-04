import { withBindings } from '$src/features/hotkeys/withBindings';
import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';

const take: HotkeyTarget = { type: 'frontend', action: 'transition' };
const intro: HotkeyTarget = { type: 'scene', scene: 'intro' };
const hotkeys: Hotkey[] = [
  { target: take, bindings: ['Space'] },
  { target: intro, bindings: ['F1'] },
];

test('replaces in place, appends new actions, drops duplicates and empty actions', () => {
  expect(withBindings(hotkeys, take, ['Space', 'Enter', 'Space'])).toEqual([
    { target: take, bindings: ['Space', 'Enter'] },
    hotkeys[1],
  ]);
  const outro: HotkeyTarget = { type: 'scene', scene: 'outro' };
  expect(withBindings(hotkeys, outro, ['F2']).at(-1)).toEqual({ target: outro, bindings: ['F2'] });
  expect(withBindings(hotkeys, take, [])).toEqual([hotkeys[1]]);
});
