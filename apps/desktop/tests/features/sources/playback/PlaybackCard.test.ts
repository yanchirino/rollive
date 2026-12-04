import { AppEvent } from '$src/shared/bindings/AppEvent';
import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import PlaybackCard from '$src/features/sources/playback/PlaybackCard.svelte';
import {
  mediaStatuses,
  watchMediaStatuses,
} from '$src/features/sources/playback/mediaStatuses.svelte';
import type { MediaStatus } from '$src/shared/bindings/MediaStatus';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';
import { emitEvent } from '$tests/support/emit';

const playing: MediaStatus = {
  source: 'clip',
  state: 'playing',
  positionMs: 84_000,
  durationMs: 190_000,
  slide: null,
};

let listener = 0;

function backend(statuses: MediaStatus[]) {
  const all = fakeBackend({
    [PluginCommand.EventListen]: (args) => {
      listener = Number(args.handler);
      return 1;
    },
    [Command.MediaStatuses]: () => statuses,
    [Command.MediaPlayPause]: () => null,
    [Command.MediaRestart]: () => null,
    [Command.MediaStop]: () => null,
    [Command.MediaSeek]: () => null,
    [Command.MediaNext]: () => null,
    [Command.MediaPrevious]: () => null,
  });
  return () =>
    all.calls.filter((c) => c.command.startsWith('media_') && c.command !== Command.MediaStatuses);
}

afterEach(() => mediaStatuses.clear());

test('media reports its state and position and drives its player', async () => {
  const sent = backend([playing]);
  await watchMediaStatuses();
  render(PlaybackCard, { source: 'clip', kind: 'media' });
  expect(screen.getByText('Reproduciendo')).toBeInTheDocument();
  expect(screen.getByText('01:24 / 03:10')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Diapositiva siguiente' })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Pausar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Reiniciar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Detener' }));
  const seek = screen.getByRole('slider', { name: 'Posición' });
  await fireEvent.input(seek, { target: { value: '90000' } });
  expect(screen.getByRole('slider', { name: 'Posición' })).toHaveValue('90000');
  await fireEvent.change(seek, { target: { value: '90000' } });
  expect(sent().map((c) => [c.command, c.args])).toEqual([
    [Command.MediaPlayPause, { source: 'clip', pause: true }],
    [Command.MediaRestart, { source: 'clip' }],
    [Command.MediaStop, { source: 'clip' }],
    [Command.MediaSeek, { source: 'clip', ms: 90_000 }],
  ]);
});

test('status events update the card; unknown sources start stopped', async () => {
  backend([]);
  await watchMediaStatuses();
  render(PlaybackCard, { source: 'clip', kind: 'media' });
  expect(screen.getByText('Detenido')).toBeInTheDocument();
  expect(screen.getByRole('slider', { name: 'Posición' })).toBeDisabled();
  emitEvent(listener, AppEvent['media-status'], [{ ...playing, state: 'error' }]);
  expect(await screen.findByText('Error')).toBeInTheDocument();
});

test('slideshows show their slide and step through it', async () => {
  const sent = backend([
    { ...playing, source: 'slides', state: 'paused', slide: { index: 2, count: 12 } },
  ]);
  await watchMediaStatuses();
  render(PlaybackCard, { source: 'slides', kind: 'slideshow' });
  expect(screen.getByText('Diapositiva')).toBeInTheDocument();
  expect(screen.getByText('3 / 12')).toBeInTheDocument();
  expect(screen.queryByRole('slider')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Reproducir' }));
  await userEvent.click(screen.getByRole('button', { name: 'Diapositiva siguiente' }));
  await userEvent.click(screen.getByRole('button', { name: 'Diapositiva anterior' }));
  expect(sent().map((c) => [c.command, c.args])).toEqual([
    [Command.MediaPlayPause, { source: 'slides', pause: false }],
    [Command.MediaNext, { source: 'slides' }],
    [Command.MediaPrevious, { source: 'slides' }],
  ]);
});
