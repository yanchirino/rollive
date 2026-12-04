import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import TransmitButton from '$src/features/streaming/TransmitButton.svelte';
import { streaming } from '$src/features/streaming/streamingStore.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import { View } from '$src/features/studio/View';
import { closeView, studio } from '$src/features/studio/studioStore.svelte';
import { prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { broadcast } from '$src/features/streaming/broadcastStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';
import { destination, setup } from '$tests/support/fixtures';
import { IDLE_STREAMING } from '$tests/support/statuses';

const twitch = destination({ id: 'd1', platform: 'twitch', name: 'Twitch' });

beforeEach(() => {
  closeView();
  Object.assign(streaming, IDLE_STREAMING);
});

test('without destinations, transmit opens settings', async () => {
  setups.active = setup('A');
  render(TransmitButton);
  await userEvent.click(screen.getByRole('button', { name: 'Transmitir' }));
  expect(studio.view).toBe(View.Settings);
});

test('starts and stops the stream', async () => {
  const startedAt = Date.now() - 3_000;
  const { calls } = fakeBackend({
    [Command.StartStreaming]: () => ({ ...IDLE_STREAMING, active: true, startedAt }),
    [Command.StopStreaming]: () => IDLE_STREAMING,
    [Command.ApplyBroadcast]: () => ['twitch'],
  });
  prefs.value = { ...DEFAULT_PREFS, destinations: [twitch] };
  setups.active = { ...setup('A'), destinations: [twitch.id] };
  render(TransmitButton);
  await userEvent.click(screen.getByRole('button', { name: 'Transmitir' }));
  const live = await screen.findByRole('button', { name: 'Detener emisión' });
  expect(live).toHaveTextContent(/EN VIVO 00:00:0[3-4]/);
  await userEvent.click(live);
  expect(await screen.findByRole('button', { name: 'Transmitir' })).toBeInTheDocument();
  expect(calls.map((c) => c.command)).toEqual([
    Command.StartStreaming,
    Command.ApplyBroadcast,
    Command.StopStreaming,
  ]);
  expect(broadcast.failed).toEqual(['twitch']);
});
