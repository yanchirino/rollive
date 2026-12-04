import { fontFamilies } from '$src/features/sources/add/fontFamilies';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, fakeBackend } from '$tests/support/backend';

test('a failed font scan is retried on the next request', async () => {
  fakeBackend({
    [Command.ListFonts]: () => {
      throw new Error('no fonts');
    },
  });
  expect(await fontFamilies()).toEqual([]);
  const { calls } = fakeBackend({ [Command.ListFonts]: () => [{ name: 'Arial', styles: [] }] });
  expect(await fontFamilies()).toEqual([{ name: 'Arial', styles: [] }]);
  await fontFamilies();
  expect(argsOf(calls, Command.ListFonts)).toHaveLength(1);
});
