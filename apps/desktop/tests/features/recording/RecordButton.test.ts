import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import RecordButton from '$src/features/recording/RecordButton.svelte';
import { recording, watchRecording } from '$src/features/recording/recordingStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';
import { IDLE_RECORDING } from '$tests/support/statuses';
import { stats } from '$src/features/stats/statsStore.svelte';

test('starts and stops a recording', async () => {
  const startedAt = Date.now() - 5_000;
  const { calls } = fakeBackend({
    [Command.StartRecording]: () => ({ ...IDLE_RECORDING, active: true, startedAt }),
    [Command.SetRecordingPaused]: (args) => ({
      ...IDLE_RECORDING,
      active: true,
      paused: args.paused,
      startedAt,
    }),
    [Command.AddMarker]: () => null,
    [Command.StopRecording]: () => ({ ...IDLE_RECORDING, files: ['/m/a.mp4'] }),
  });
  render(RecordButton, { disabled: false });
  await userEvent.click(screen.getByRole('button', { name: 'Grabar' }));
  expect(await screen.findByRole('button', { name: 'Detener grabación' })).toHaveTextContent(
    /REC 00:00:0[5-6]/,
  );
  await userEvent.click(screen.getByRole('button', { name: 'Pausar grabación' }));
  await userEvent.click(await screen.findByRole('button', { name: 'Reanudar grabación' }));
  await userEvent.click(screen.getByRole('button', { name: 'Añadir marcador' }));
  await userEvent.click(screen.getByRole('button', { name: 'Detener grabación' }));
  expect(recording.files).toEqual(['/m/a.mp4']);
  expect(calls.map((c) => c.command)).toEqual([
    Command.StartRecording,
    Command.SetRecordingPaused,
    Command.SetRecordingPaused,
    Command.AddMarker,
    Command.StopRecording,
  ]);
  expect(calls[3]?.args).toEqual({ title: 'Marcador 1' });
});

test('disabled without setup and status loads on watch', async () => {
  render(RecordButton, { disabled: true });
  expect(screen.getByRole('button', { name: 'Grabar' })).toBeDisabled();
  const stop = await watchRecording();
  expect(recording.active).toBe(false);
  stop();
});

test('a slow disk shows its badge next to the running recording', () => {
  Object.assign(recording, { ...IDLE_RECORDING, active: true, startedAt: Date.now() });
  stats.slowDisk = true;
  render(RecordButton, { disabled: false });
  expect(screen.getByText('Disco lento')).toBeInTheDocument();
  stats.slowDisk = false;
  Object.assign(recording, IDLE_RECORDING);
});
