import { acceleratorOf, keyCaps } from '$src/features/hotkeys/accelerator';
import { keydown as key } from '$tests/features/hotkeys/keydown';

test('builds accelerators from physical keys and shows key caps', () => {
  expect(acceleratorOf(key({ key: 'µ', code: 'KeyM', altKey: true }))).toBe('Alt+M');
  expect(acceleratorOf(key({ key: '!', code: 'Digit1', metaKey: true, shiftKey: true }))).toBe(
    'CmdOrCtrl+Shift+1',
  );
  expect(acceleratorOf(key({ key: ' ', code: 'Space' }))).toBe('Space');
  expect(acceleratorOf(key({ key: 'F13', code: 'F13' }))).toBe('F13');
  expect(acceleratorOf(key({ key: '-', code: 'Minus', ctrlKey: true }))).toBe('CmdOrCtrl+-');
  expect(acceleratorOf(key({ key: 'Shift', code: 'ShiftLeft', shiftKey: true }))).toBeNull();
  expect(keyCaps('CmdOrCtrl+Shift+Alt+S')).toEqual(['⌘', '⇧', '⌥', 'S']);
});
