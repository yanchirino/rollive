import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import MixerPanel from '$src/features/mixer/MixerPanel.svelte';
import { contextMenu } from '$src/shared/ui/contextMenuStore.svelte';
import { applyLevels } from '$src/features/mixer/levels.svelte';
import { DEFAULT_SOURCE_AUDIO } from '$src/features/mixer/DEFAULT_SOURCE_AUDIO';
import { View } from '$src/features/studio/View';
import { studio } from '$src/features/studio/studioStore.svelte';
import { argsOf, fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

function setup() {
  const current = richSetup();
  const backend = fakeBackend({
    ['set_source_audio']: () => current,
    ['apply_scene_command']: () => current,
  });
  render(MixerPanel, { setup: current });
  const sent = () => argsOf(backend.calls, 'set_source_audio');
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

test('mixer action opens the full mixer', async () => {
  setup();
  await userEvent.click(screen.getByRole('button', { name: 'Mezclador de audio' }));
  expect(studio.view).toBe(View.Mixer);
});

test('right-clicking a channel offers its source menu', async () => {
  const { scene } = setup();
  const choose = async (label: string) => {
    await fireEvent.contextMenu(screen.getByRole('group', { name: 'Micrófono' }));
    contextMenu.open?.items.find((item) => item.label === label)?.onselect?.();
  };
  await choose('Propiedades y filtros');
  expect([studio.view, studio.propertiesScene, studio.propertiesItem]).toEqual([
    View.SourceProperties,
    's1',
    'mic-item',
  ]);
  await choose('Eliminar');
  expect(scene()).toEqual([{ op: 'removeItem', scene: 's1', item: 'mic-item' }]);
});

test('a channel without signal reads minus infinity', async () => {
  setup();
  applyLevels([{ source: 'mic', peakDb: [-90, -90], inputPeakDb: [-90, -90] }], 1e9);
  expect(await screen.findByText('-∞ dB')).toBeInTheDocument();
});

test('muted channel shows silence', () => {
  const current = richSetup();
  current.audio.sources = { mic: { ...DEFAULT_SOURCE_AUDIO, muted: true } };
  render(MixerPanel, { setup: current });
  expect(screen.getByText('SILENCIO')).toBeInTheDocument();
});

test('a program without sound shows a placeholder', () => {
  const current = richSetup();
  render(MixerPanel, { setup: { ...current, scenes: { ...current.scenes, program: 's3' } } });
  expect(screen.getByText('Sin fuentes de audio')).toBeInTheDocument();
});
