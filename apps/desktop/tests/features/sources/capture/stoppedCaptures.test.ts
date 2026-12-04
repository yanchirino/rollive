import { AppEvent } from '$src/shared/bindings/AppEvent';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import {
  stoppedCaptures,
  watchStoppedCaptures,
} from '$src/features/sources/capture/stoppedCaptures.svelte';
import SettingsTab from '$src/features/sources/properties/SettingsTab.svelte';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';
import { emitEvent } from '$tests/support/emit';
import { source } from '$tests/support/source';

test('stopped captures load now, follow events and restart from properties', async () => {
  let handler = 0;
  const { calls } = fakeBackend({
    [Command.StoppedCaptures]: () => ['screen'],
    [Command.RestartCapture]: () => null,
    [Command.ListDisplays]: () => [{ id: '1', name: 'Pantalla', width: 3024, height: 1964 }],
    [PluginCommand.EventListen]: (args) => {
      handler = Number(args.handler);
      return 1;
    },
  });
  await watchStoppedCaptures();
  expect([...stoppedCaptures]).toEqual(['screen']);
  const display = source('screen', 'Pantalla', {
    type: 'display',
    displayId: '1',
    showCursor: true,
    hideRollive: true,
  });
  render(SettingsTab, { source: display, scenes: [] });
  const restart = screen.getByRole('button', { name: 'Reiniciar captura' });
  await userEvent.click(restart);
  expect(calls.at(-1)).toMatchObject({
    command: Command.RestartCapture,
    args: { source: 'screen' },
  });
  emitEvent(handler, AppEvent['capture-state'], []);
  expect(stoppedCaptures.size).toBe(0);
  await screen.findByRole('button', { name: 'Reiniciar captura' });
  expect(restart).toBeDisabled();
});
