import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import MixerPanel from '$src/features/mixer/MixerPanel.svelte';
import { applyLevels } from '$src/features/mixer/levels.svelte';
import { DEFAULT_SOURCE_AUDIO } from '$src/features/mixer/DEFAULT_SOURCE_AUDIO';
import { Command } from '$src/shared/ipc/Command';
import { View } from '$src/features/studio/View';
import { studio } from '$src/features/studio/studioStore.svelte';
import { argsOf, fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

function setup() {
  const current = richSetup();
  const backend = fakeBackend({
    [Command.SetSourceAudio]: () => current,
    [Command.ApplySceneCommand]: () => current,
  });
  render(MixerPanel, { setup: current });
  const sent = () => argsOf(backend.calls, Command.SetSourceAudio);
  const scene = () => sceneCommands(backend.calls);
  return { sent, scene };
}

test('shows audio sources of the program scene with live level', async () => {
  setup();
  expect(screen.getByText('Micrófono')).toBeInTheDocument();
  expect(screen.queryByText('Cámara')).not.toBeInTheDocument();
  applyLevels([{ source: 'mic', peakDb: [-12.4, -20], inputPeakDb: [-6, -10] }]);
  expect(await screen.findByText('-12.4 dB')).toBeInTheDocument();
});

test('mute, monitor and fader send source audio', async () => {
  const { sent } = setup();
  await userEvent.click(screen.getByRole('button', { name: 'Silenciar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Monitorizar' }));
  await fireEvent.change(screen.getByRole('slider', { name: 'Volumen de Micrófono' }), {
    target: { value: '0' },
  });
  expect(sent()).toEqual([
    { source: 'mic', audio: expect.objectContaining({ muted: true }) },
    { source: 'mic', audio: expect.objectContaining({ monitoring: 'monitorAndOutput' }) },
    { source: 'mic', audio: expect.objectContaining({ volumeDb: -96 }) },
  ]);
});

test('mixer action opens advanced audio', async () => {
  setup();
  await userEvent.click(screen.getByRole('button', { name: 'Propiedades avanzadas de audio' }));
  expect(studio.view).toBe(View.AdvancedAudio);
});

test('channel menu opens properties and removes the source from the program scene', async () => {
  const { scene } = setup();
  const open = () => userEvent.click(screen.getByRole('button', { name: 'Opciones de la fuente' }));
  await open();
  await userEvent.click(screen.getByRole('menuitem', { name: 'Propiedades y filtros' }));
  expect([studio.view, studio.propertiesScene, studio.propertiesItem]).toEqual([
    View.SourceProperties,
    's1',
    'mic-item',
  ]);
  await open();
  await userEvent.click(screen.getByRole('menuitem', { name: 'Eliminar' }));
  expect(scene()).toEqual([{ op: 'removeItem', scene: 's1', item: 'mic-item' }]);
});

test('muted channel shows silence', () => {
  const current = richSetup();
  current.audio.sources = { mic: { ...DEFAULT_SOURCE_AUDIO, muted: true } };
  render(MixerPanel, { setup: current });
  expect(screen.getByText('SILENCIO')).toBeInTheDocument();
});
