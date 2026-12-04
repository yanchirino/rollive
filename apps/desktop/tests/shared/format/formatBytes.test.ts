import { formatBytes } from '$src/shared/format/formatBytes';

test('small sizes stay in bytes', () => {
  expect(formatBytes(512)).toBe('512 B');
});
