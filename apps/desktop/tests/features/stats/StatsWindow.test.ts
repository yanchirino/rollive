import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import StatsWindow from '$src/features/stats/StatsWindow.svelte';
import { stats } from '$src/features/stats/statsStore.svelte';
import { recording } from '$src/features/recording/recordingStore.svelte';
import { streaming, watchStreaming } from '$src/features/streaming/streamingStore.svelte';
import { prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';
import { destination, setup } from '$tests/support/fixtures';
import { IDLE_STREAMING } from '$tests/support/statuses';
import { systemStats } from '$tests/support/systemStats';

const kick = destination({ id: 'k', platform: 'kick', name: 'Kick' });

test('shows system cards and one row per active output', async () => {
  let bytes = 0;
  fakeBackend({
    [Command.StreamingStatus]: () => {
      bytes += 750_000;
      return {
        active: true,
        startedAt: Date.now() - 61_000,
        links: [
          {
            id: 'k',
            state: 'reconnecting',
            bytesSent: bytes,
            sentPackets: 99,
            droppedPackets: 1,
            attempt: 2,
            congestion: 0.59,
            bufferedMs: 1450,
          },
        ],
        fallback: true,
      };
    },
  });
  vi.useFakeTimers({ toFake: ['Date'] });
  await watchStreaming();
  vi.advanceTimersByTime(1000);
  await watchStreaming();
  vi.useRealTimers();
  Object.assign(
    stats,
    systemStats({
      cpuPercent: 6.2,
      ramMb: 412,
      ramTotalMb: 32768,
      renderMs: 4.2,
      readbackMs: 1.1,
      renderedFrames: 151_200,
      laggedFrames: 4,
      encodedFrames: 151_200,
      skippedFrames: 152,
      recordingKbps: 18_000,
      recordingQueueMs: 120,
      slowDisk: true,
      diskFreeBytes: 54_000_000_000,
      diskSecondsLeft: 36_000,
    }),
  );
  Object.assign(recording, {
    active: true,
    paused: false,
    startedAt: Date.now() - 5000,
    files: [],
    fallback: true,
  });
  const onclose = vi.fn();
  prefs.value = { ...DEFAULT_PREFS, destinations: [kick] };
  render(StatsWindow, { setup: { ...setup('A'), destinations: [kick.id] }, onclose });
  const card = (name: string) => screen.getByRole('region', { name });
  expect(within(card('FPS')).getByText('60,0')).toBeInTheDocument();
  expect(within(card('CPU')).getByText('6,2 %')).toBeInTheDocument();
  expect(within(card('CPU')).getByText('Rollive · sistema 40,0 %')).toBeInTheDocument();
  expect(within(card('RAM')).getByText('Rollive · sistema 0,5 de 32 GB')).toBeInTheDocument();
  expect(within(card('Fotogramas omitidos')).getByText('0,10 %')).toBeInTheDocument();
  expect(
    within(card('Fotogramas omitidos')).getByText('codificación · 152 de 151.200'),
  ).toBeInTheDocument();
  expect(within(card('Fotogramas retrasados')).getByText('0,00 %')).toBeInTheDocument();
  expect(within(card('Disco')).getByText('≈ 10 h de grabación')).toBeInTheDocument();
  expect(screen.getByText('Tiempo de render').lastChild).toHaveTextContent('4,2 ms');
  expect(screen.getByText('Readback').lastChild).toHaveTextContent('1,1 ms');
  expect(screen.getByText('Grabando')).toBeInTheDocument();
  expect(screen.getByText('Disco lento')).toBeInTheDocument();
  expect(screen.getByText('120 ms')).toBeInTheDocument();
  expect(screen.getByText('18.000 kbps')).toBeInTheDocument();
  expect(screen.getAllByRole('img', { name: 'Codificador de respaldo: x264' })).toHaveLength(2);
  const row = screen.getByText(/Kick · Kick/).closest('tr');
  expect(row).not.toBeNull();
  const cells = within(row as HTMLElement);
  expect(cells.getByText('Reconectando')).toBeInTheDocument();
  expect(cells.getByText('6000 kbps')).toBeInTheDocument();
  expect(cells.getByText('59 %')).toBeInTheDocument();
  expect(cells.getByText('1450 ms')).toBeInTheDocument();
  expect(cells.getByText(/00:01:0[01]/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Cerrar' }));
  expect(onclose).toHaveBeenCalled();
  Object.assign(streaming, IDLE_STREAMING);
  recording.active = false;
  recording.fallback = false;
  stats.slowDisk = false;
});

test('the disk card says when there is no estimate', () => {
  Object.assign(stats, { diskSecondsLeft: null, encodedFrames: 0, renderedFrames: 0 });
  render(StatsWindow, { setup: setup('A'), onclose: vi.fn() });
  expect(screen.getByText('sin estimación')).toBeInTheDocument();
  expect(screen.getAllByText('0,00 %')).toHaveLength(2);
});
