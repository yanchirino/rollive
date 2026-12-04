import { hotkeyInfo } from '$src/features/hotkeys/hotkeyCatalog';
import { intro } from '$tests/features/hotkeys/sampleHotkeys';

test('every target kind has its label', () => {
  expect(hotkeyInfo(intro).label).toBe('hotkeys.selectScene');
  expect(hotkeyInfo({ type: 'item', scene: 's', item: 'i', action: 'hide' }).label).toBe(
    'hotkeys.hide',
  );
  expect(hotkeyInfo({ type: 'quickTransition', quick: 'q' }).label).toBe('hotkeys.quickTransition');
});
