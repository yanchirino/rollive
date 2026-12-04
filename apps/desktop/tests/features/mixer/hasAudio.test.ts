import { hasAudio } from '$src/features/mixer/hasAudio';

test('a colour source has no audio', () => {
  expect(hasAudio({ type: 'color', rgba: 0, width: 1920, height: 1080 })).toBe(false);
});
