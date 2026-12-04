import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import EncoderEditor from '$src/features/settings/output/encoder/EncoderEditor.svelte';
import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';
import { encoder, hardwareEncoder } from '$tests/support/fixtures';
import { typeInto } from '$tests/support/typeInto';

const toolbox: VideoEncoderSettings = {
  family: 'videoToolbox',
  codec: 'h264',
  rateControl: 'abr',
  bitrateKbps: 6000,
  quality: 60,
  limitBitrate: false,
  maxBitrateKbps: 6000,
  maxBitrateWindowMs: 1500,
  keyintS: 2,
  profile: 'high',
  bframes: true,
  spatialAq: 'auto',
};

const options = (label: string) =>
  [...(screen.getByLabelText(label) as HTMLSelectElement).options].map((o) => o.value);

test('x264 edits rate control, CRF, buffer, preset, profile, tune and options', async () => {
  const props = $state({ encoder: { ...encoder } as VideoEncoderSettings, streaming: true });
  render(EncoderEditor, { props });
  await vi.waitFor(() => expect(options('Codificador de vídeo')).toContain('videoToolboxHevc'));
  expect(options('Codificador de vídeo')).not.toContain('proRes');
  await userEvent.click(screen.getByRole('radio', { name: 'CRF' }));
  expect(screen.queryByLabelText('Bitrate')).not.toBeInTheDocument();
  await typeInto('CRF', '99');
  await userEvent.click(screen.getByRole('switch', { name: 'Tamaño de búfer propio' }));
  await typeInto('Tamaño de búfer', '4000');
  await typeInto('Fotogramas clave', '5');
  await userEvent.selectOptions(screen.getByLabelText('Preset'), 'slow');
  await userEvent.selectOptions(screen.getByLabelText('Perfil'), 'high');
  await userEvent.selectOptions(screen.getByLabelText('Ajuste'), 'zeroLatency');
  expect(screen.getByRole('option', { name: 'zerolatency' })).toBeInTheDocument();
  await userEvent.type(screen.getByLabelText('Opciones de x264'), 'bframes=0');
  expect(props.encoder).toMatchObject({
    rateControl: 'crf',
    crf: 51,
    useBuffer: true,
    bufferKbps: 4000,
    keyintS: 5,
    preset: 'slow',
    profile: 'high',
    tune: 'zeroLatency',
    options: 'bframes=0',
  });
});

test('switching encoder loads its defaults and shows its own settings', async () => {
  const { calls } = fakeBackend({ [Command.EncoderDefaults]: () => toolbox });
  const props = $state({ encoder: { ...encoder } as VideoEncoderSettings, streaming: false });
  render(EncoderEditor, { props });
  await vi.waitFor(() => expect(options('Codificador de vídeo')).toContain('proRes'));
  await userEvent.selectOptions(screen.getByLabelText('Codificador de vídeo'), 'videoToolboxH264');
  expect(calls.at(-1)).toEqual({
    command: Command.EncoderDefaults,
    args: { id: 'videoToolboxH264' },
  });
  await userEvent.click(await screen.findByRole('radio', { name: 'CRF' }));
  await typeInto('Calidad', '75');
  await userEvent.click(screen.getByRole('switch', { name: 'Limitar bitrate' }));
  await typeInto('Bitrate máximo', '9000');
  await typeInto('Ventana de bitrate', '50');
  await userEvent.selectOptions(screen.getByLabelText('Perfil'), 'main');
  await userEvent.click(screen.getByRole('switch', { name: 'Fotogramas B' }));
  await userEvent.selectOptions(screen.getByLabelText('Cuantización adaptativa'), 'disabled');
  expect(props.encoder).toMatchObject({
    rateControl: 'crf',
    quality: 75,
    limitBitrate: true,
    maxBitrateKbps: 9000,
    maxBitrateWindowMs: 100,
    profile: 'main',
    bframes: false,
    spatialAq: 'disabled',
  });
  await userEvent.click(screen.getByRole('radio', { name: 'ABR' }));
  await typeInto('Bitrate', '7000');
  expect(props.encoder).toMatchObject({ rateControl: 'abr', bitrateKbps: 7000 });
});

test('ProRes picks a variant', async () => {
  const props = $state({
    encoder: { family: 'proRes', variant: 'standard' } as VideoEncoderSettings,
    streaming: false,
  });
  render(EncoderEditor, { props });
  await userEvent.selectOptions(screen.getByLabelText('Variante'), 'hq');
  expect(props.encoder).toEqual({ family: 'proRes', variant: 'hq' });
});

test('GPU encoders show their presets, rate control, CQP and B-frames', async () => {
  const props = $state({
    encoder: { family: 'nvenc', preset: 'p5', ...hardwareEncoder } as VideoEncoderSettings,
    streaming: true,
  });
  render(EncoderEditor, { props });
  expect(screen.getByLabelText('Codificador de vídeo')).toHaveDisplayValue('NVIDIA NVENC H.264');
  await userEvent.selectOptions(screen.getByLabelText('Preset'), 'p7');
  await userEvent.click(screen.getByRole('radio', { name: 'VBR' }));
  await typeInto('Bitrate máximo', '8000');
  await userEvent.click(screen.getByRole('radio', { name: 'CQP' }));
  await typeInto('CQP', '0');
  await typeInto('Fotogramas B', '9');
  await typeInto('Fotogramas clave', '30');
  await userEvent.selectOptions(screen.getByLabelText('Perfil'), 'baseline');
  expect(props.encoder).toMatchObject({
    preset: 'p7',
    rateControl: 'cqp',
    maxBitrateKbps: 8000,
    cqp: 1,
    bframes: 4,
    keyintS: 10,
    profile: 'baseline',
  });
  props.encoder = { family: 'qsv', preset: 'balanced', ...hardwareEncoder, codec: 'hevc' };
  await vi.waitFor(() => expect(options('Preset')).toContain('quality'));
  await userEvent.selectOptions(screen.getByLabelText('Preset'), 'quality');
  expect(options('Perfil')).toEqual(['main', 'main10']);
  expect(props.encoder).toMatchObject({ preset: 'quality' });
  props.encoder = { family: 'vaapi', ...hardwareEncoder };
  await vi.waitFor(() => expect(screen.queryByLabelText('Preset')).not.toBeInTheDocument());
});
