import { sameTarget, targetKey } from '$src/features/hotkeys/sameTarget';
import { intro, transition } from '$tests/features/hotkeys/sampleHotkeys';

test('targets match by value and key apart', () => {
  expect(sameTarget(intro, { scene: 'intro', type: 'scene' })).toBe(true);
  expect(targetKey(intro)).not.toBe(targetKey(transition));
});
