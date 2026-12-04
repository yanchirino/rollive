import { uniqueName } from '$src/features/transition/uniqueName';
import { tbarResets } from '$src/features/transition/tbarResets';
import { quickLabel } from '$src/features/transition/quickLabel';
import { hasDuration } from '$src/features/transition/hasDuration';
import { basename } from '$src/shared/files/basename';
import { richSetup } from '$tests/support/collection';

test('names a copy with the first free number', () => {
  expect(uniqueName('Barrido', [])).toBe('Barrido');
  expect(uniqueName('Barrido', ['Barrido', 'Barrido (2)'])).toBe('Barrido (3)');
});

test('the T-bar resets within a tenth of either end', () => {
  expect(tbarResets(0)).toBe(true);
  expect(tbarResets(102)).toBe(true);
  expect(tbarResets(512)).toBe(false);
  expect(tbarResets(922)).toBe(true);
});

test('quick labels name the transition and its duration when timed', () => {
  const { transitions } = richSetup();
  const [cut, fade, black] = transitions.quick;
  expect(cut && quickLabel(cut, transitions.list)).toBe('Corte');
  expect(fade && quickLabel(fade, transitions.list)).toBe('Fundido 300 ms');
  expect(black && quickLabel(black, transitions.list)).toBe('Fundido a negro');
  expect(cut && quickLabel({ ...cut, transition: 'gone' }, transitions.list)).toBe('');
});

test('only timed kinds take a duration', () => {
  expect(hasDuration('fade')).toBe(true);
  expect(hasDuration('cut')).toBe(false);
  expect(hasDuration('stinger')).toBe(false);
});

test('file names drop their folders', () => {
  expect(basename('C:\\clips\\a.webm')).toBe('a.webm');
  expect(basename('/clips/b.mov')).toBe('b.mov');
});
