import type { Operation } from '$src/shared/bindings/OperationMap';
import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { DEFAULT_SOURCE_AUDIO } from '$src/features/mixer/DEFAULT_SOURCE_AUDIO';
import AdvancedAudioWindow from '$src/features/mixer/advanced/AdvancedAudioWindow.svelte';
import { balanceLabel } from '$src/features/mixer/advanced/balanceLabel';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { typeInto } from '$tests/support/typeInto';

function setup() {
  const current = richSetup();
  current.audio.sources.mic = {
    ...DEFAULT_SOURCE_AUDIO,
    pushToMute: { enabled: true, delayMs: 0 },
  };
  const backend = fakeBackend({
    ['set_source_audio']: () => current,
    ['set_track_names']: () => current,
  });
  const onclose = vi.fn();
  render(AdvancedAudioWindow, { setup: current, onclose });
  const sent = (command: Operation) => argsOf(backend.calls, command);
  return { sent, onclose };
}

test('every column edits the source audio', async () => {
  const { sent } = setup();
  await typeInto('Volumen de Micrófono', '-80');
  await userEvent.click(screen.getByRole('checkbox', { name: 'Mono' }));
  await fireEvent.change(screen.getByRole('slider', { name: 'Balance' }), {
    target: { value: '-0.3' },
  });
  await typeInto('Sincronía', '40.4');
  await userEvent.selectOptions(
    screen.getByRole('combobox', { name: 'Monitorización' }),
    'monitorOnly',
  );
  await userEvent.click(screen.getByRole('checkbox', { name: 'Pista 3 de Micrófono' }));
  await userEvent.click(screen.getByRole('checkbox', { name: 'Pulsar para hablar' }));
  await typeInto('Retardo de Pulsar para silenciar', '250');
  expect(sent('set_source_audio').map((a) => a.audio)).toEqual([
    expect.objectContaining({ volumeDb: -80 }),
    expect.objectContaining({ mono: true }),
    expect.objectContaining({ balance: -0.3 }),
    expect.objectContaining({ syncOffsetMs: 40 }),
    expect.objectContaining({ monitoring: 'monitorOnly' }),
    expect.objectContaining({ tracks: 0b11_1011 }),
    expect.objectContaining({ pushToTalk: { enabled: true, delayMs: 0 } }),
    expect.objectContaining({ pushToMute: { enabled: true, delayMs: 250 } }),
  ]);
});

test('track names save, filter shows every audio source and close works', async () => {
  const { sent, onclose } = setup();
  const voice = screen.getByRole('textbox', { name: 'Pista 2' });
  await userEvent.type(voice, ' Voz ');
  voice.blur();
  expect(sent('set_track_names')).toEqual([{ names: ['', 'Voz', '', '', '', ''] }]);
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Mostrar' }), 'all');
  expect(screen.getByText('Micrófono')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Cerrar' }));
  expect(onclose).toHaveBeenCalledOnce();
});

test('balance reads as side and amount', () => {
  expect(balanceLabel(0, 'I', 'D', 'C')).toBe('C');
  expect(balanceLabel(-0.3, 'I', 'D', 'C')).toBe('I 30');
  expect(balanceLabel(1, 'I', 'D', 'C')).toBe('D 100');
});
