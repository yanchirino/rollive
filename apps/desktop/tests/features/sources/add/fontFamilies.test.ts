import { fontFamilies } from '$src/features/sources/add/fontFamilies';
import { argsOf, fakeBackend } from '$tests/support/backend';

test('a failed font scan is retried on the next request', async () => {
  fakeBackend({
    ['list_fonts']: () => {
      throw new Error('no fonts');
    },
  });
  expect(await fontFamilies()).toEqual([]);
  const { calls } = fakeBackend({ ['list_fonts']: () => [{ name: 'Arial', styles: [] }] });
  expect(await fontFamilies()).toEqual([{ name: 'Arial', styles: [] }]);
  await fontFamilies();
  expect(argsOf(calls, 'list_fonts')).toHaveLength(1);
});
