import { AppEvent } from '$src/shared/bindings/AppEvent';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ScreenDeniedButton from '$src/features/sources/capture/ScreenDeniedButton.svelte';
import { watchScreenDenied } from '$src/features/sources/capture/screenDenied.svelte';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';
import { emitEvent } from '$tests/support/emit';

test('a refused screen capture offers System Settings until it is allowed', async () => {
  let handler = 0;
  const { calls } = fakeBackend({
    ['screen_denied']: () => true,
    ['plugin:opener|open_url']: () => null,
    [PluginCommand.EventListen]: (args) => {
      handler = Number(args.handler);
      return 1;
    },
  });
  await watchScreenDenied();
  render(ScreenDeniedButton);
  await userEvent.click(screen.getByRole('button', { name: 'Sin permiso de pantalla' }));
  expect(calls.at(-1)).toMatchObject({
    command: 'plugin:opener|open_url',
    args: { url: expect.stringContaining('Privacy_ScreenCapture') as string },
  });
  emitEvent(handler, AppEvent['screen-denied'], false);
  await vi.waitFor(() => expect(screen.queryByRole('button')).toBeNull());
});
