import { fireEvent, render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { mockConvertFileSrc } from '@tauri-apps/api/mocks';
import RecordingsView from '$src/features/recordings/RecordingsView.svelte';
import { localDay } from '$src/features/recordings/localDay';
import type { RecordingInfo } from '$src/shared/bindings/RecordingInfo';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend } from '$tests/support/backend';

const base: RecordingInfo = {
  name: 'Ep. 42',
  path: '/m/Ep. 42.mp4',
  folder: null,
  sizeBytes: 8_400_000_000,
  durationMs: 4_368_000,
  width: 1920,
  height: 1080,
  fps: 60,
  codec: 'h264',
  recovered: false,
  replay: false,
  modifiedMs: Date.UTC(2026, 10, 30, 18, 4),
  markers: [{ atMs: 522_000, title: 'Intro' }],
  isoTracks: ['Cámara 1'],
};
const recovered: RecordingInfo = {
  ...base,
  name: 'Corte',
  path: '/m/Corte.mp4',
  recovered: true,
  modifiedMs: Date.now(),
  markers: [],
  isoTracks: [],
};
const replay: RecordingInfo = {
  ...base,
  name: 'Repetición 2026-12-01',
  path: '/m/Repetición.mp4',
  replay: true,
  modifiedMs: Date.now() - 60 * 86_400_000,
  markers: [],
  isoTracks: [],
};

function setup(confirm = true) {
  mockConvertFileSrc('macos');
  return fakeBackend({
    [Command.ListRecordings]: () => [base, recovered, replay],
    [Command.RecordingsStorage]: () => ({ freeBytes: 400 * 1024 ** 3, totalBytes: 1024 ** 4 }),
    [Command.RecordingThumbnail]: () => '/c/t.png',
    [Command.ExportRecording]: () => null,
    [Command.DeleteRecording]: () => null,
    [PluginCommand.DialogSave]: () => '/out.mp4',
    [PluginCommand.DialogMessage]: () => (confirm ? 'Borrar' : 'Cancelar'),
    [PluginCommand.RevealItemInDir]: () => null,
  });
}

test('lists recordings with detail, markers, iso tracks and storage', async () => {
  setup();
  render(RecordingsView, { onclose: vi.fn() });
  expect(await screen.findByRole('heading', { name: 'Ep. 42' })).toBeInTheDocument();
  expect(screen.getByText('400.0 GB libres de 1.0 TB')).toBeInTheDocument();
  expect(screen.getByText('Cámara 1')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: /Intro/ }));
  expect(screen.getByText(/1920×1080 · 60 fps · H264/)).toBeInTheDocument();
});

test('date presets, range and selection', async () => {
  setup();
  render(RecordingsView, { onclose: vi.fn() });
  await screen.findByRole('heading', { name: 'Ep. 42' });
  await userEvent.click(screen.getByRole('button', { name: 'Hoy' }));
  expect(screen.getByRole('heading', { name: 'Corte' })).toBeInTheDocument();
  expect(within(screen.getByRole('dialog')).getAllByText('Recuperada').length).toBeGreaterThan(0);
  expect(screen.queryByRole('button', { name: /Repetición 2026/ })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Esta semana' }));
  expect(screen.getByRole('button', { name: /Corte/ })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Repetición 2026/ })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Todas' }));
  const day = localDay(new Date(replay.modifiedMs));
  const from = screen.getByLabelText('Desde');
  const to = screen.getByLabelText('Hasta');
  await fireEvent.input(to, { target: { value: day } });
  await fireEvent.change(to);
  await fireEvent.input(from, { target: { value: localDay(new Date()) } });
  await fireEvent.change(from);
  expect(to).toHaveValue(localDay(new Date()));
  await fireEvent.input(from, { target: { value: '2000-01-01' } });
  await fireEvent.change(from);
  await fireEvent.input(to, { target: { value: '2000-01-01' } });
  await fireEvent.change(to);
  expect(screen.getByText('Sin grabaciones')).toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: 'Corte' })).not.toBeInTheDocument();
  await fireEvent.input(to, { target: { value: day } });
  await fireEvent.change(to);
  expect(screen.queryByRole('button', { name: /Corte/ })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: /Repetición 2026/ }));
  expect(screen.getByRole('heading', { name: 'Repetición 2026-12-01' })).toBeInTheDocument();
});

test('reveal, export and delete', async () => {
  const { calls } = setup();
  render(RecordingsView, { onclose: vi.fn() });
  await screen.findByRole('heading', { name: 'Ep. 42' });
  await userEvent.click(screen.getByRole('button', { name: 'Revelar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Exportar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Borrar' }));
  const commands = calls.map((c) => c.command);
  expect(commands).toContain(PluginCommand.RevealItemInDir);
  expect(argsOf(calls, Command.ExportRecording)[0]).toEqual({
    path: '/m/Ep. 42.mp4',
    destination: '/out.mp4',
  });
  expect(argsOf(calls, Command.DeleteRecording)[0]).toEqual({
    info: { path: '/m/Ep. 42.mp4', folder: null },
  });
});

test('delete can be cancelled', async () => {
  const { calls } = setup(false);
  render(RecordingsView, { onclose: vi.fn() });
  await screen.findByRole('heading', { name: 'Ep. 42' });
  await userEvent.click(screen.getByRole('button', { name: 'Borrar' }));
  expect(calls.some((c) => c.command === Command.DeleteRecording)).toBe(false);
});

test('closes from the footer', async () => {
  setup();
  const onclose = vi.fn();
  render(RecordingsView, { onclose });
  await userEvent.click(screen.getByRole('button', { name: 'Cerrar' }));
  expect(onclose).toHaveBeenCalled();
});
