import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { applyLevels } from '$src/features/mixer/levels.svelte';
import MixerWindow from '$src/features/mixer/window/MixerWindow.svelte';
import { faderMarks, meterMarks } from '$src/features/mixer/window/scaleMarks';
import { View } from '$src/features/studio/View';
import { studio } from '$src/features/studio/studioStore.svelte';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

test('sets level and mute, warns of clipping and opens the source audio settings', async () => {
  const current = richSetup();
  const { calls } = fakeBackend({ ['set_source_audio']: () => current });
  const { container } = render(MixerWindow, { setup: current, onclose: vi.fn() });
  const level = screen.getByRole('spinbutton', { name: 'Nivel de Micrófono en dB' });
  await fireEvent.input(level, { target: { value: '-3.5' } });
  await fireEvent.change(level);
  await userEvent.click(screen.getByRole('button', { name: 'Silenciar' }));
  expect(argsOf(calls, 'set_source_audio')).toEqual([
    { source: 'mic', audio: expect.objectContaining({ volumeDb: -3.5 }) },
    { source: 'mic', audio: expect.objectContaining({ muted: true }) },
  ]);
  expect(container.querySelector('.clipping')).toBeNull();
  applyLevels([{ source: 'mic', peakDb: [-3, -3], inputPeakDb: [-1, -1] }]);
  await vi.waitFor(() => expect(container.querySelector('.clipping')).not.toBeNull());
  await userEvent.click(screen.getByRole('button', { name: 'Propiedades avanzadas de audio' }));
  expect(studio.view).toBe(View.AdvancedAudio);
});

test('says so when the program has no sound', () => {
  const current = richSetup();
  current.scenes.program = 's2';
  render(MixerWindow, { setup: current, onclose: vi.fn() });
  expect(screen.getByText('Sin fuentes de audio')).toBeInTheDocument();
});

test('scales span their whole track', () => {
  const ends = (marks: { at: number }[]) => [
    Math.min(...marks.map((m) => m.at)),
    Math.max(...marks.map((m) => m.at)),
  ];
  expect(ends(meterMarks())).toEqual([0, 1]);
  expect(ends(faderMarks('-∞'))).toEqual([0, 1]);
});
