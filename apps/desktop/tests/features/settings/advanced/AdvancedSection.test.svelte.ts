import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import AdvancedSection from '$src/features/settings/advanced/AdvancedSection.svelte';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { draftOf } from '$tests/support/draft';
import { setup } from '$tests/support/fixtures';
import { typeInto } from '$tests/support/typeInto';
import { source } from '$tests/support/source';

const camera = source('cam', 'Cámara', { type: 'color', rgba: 0, width: 1920, height: 1080 });

function backend(state: string) {
  return fakeBackend({
    [Command.Plugins]: () => [],
    [Command.OpenCameraExtensionSettings]: () => null,
    [Command.VirtualCameraStatus]: () => ({
      available: false,
      active: false,
      state,
      output: { type: 'program' },
    }),
  });
}

test('color conversion is edited within the nits ranges', async () => {
  backend('requiresSigning');
  const base = setup('A');
  const props = $state({ draft: draftOf(base), collection: base.scenes });
  render(AdvancedSection, { props });
  await userEvent.selectOptions(screen.getByLabelText('Formato de color'), 'p010');
  expect(screen.getByRole('option', { name: 'BGRA' })).toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText('Espacio de color'), 'bt2100Pq');
  await userEvent.click(screen.getByRole('radio', { name: 'Completo' }));
  await typeInto('Blanco SDR', '20');
  await typeInto('Pico HDR', '20000');
  expect(props.draft.video.color).toEqual({
    format: 'p010',
    space: 'bt2100Pq',
    range: 'full',
    sdrWhiteNits: 80,
    hdrPeakNits: 10000,
  });
  expect(await screen.findByText('Requiere firma')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Abrir Ajustes del Sistema/ })).toBeNull();
});

test('the virtual camera output is a scene, a source, program or preview', async () => {
  const { calls } = backend('awaitingApproval');
  const base = setup('A');
  const collection = { ...base.scenes, sources: [camera] };
  const props = $state({ draft: draftOf(base), collection });
  render(AdvancedSection, { props });
  await userEvent.selectOptions(screen.getByLabelText('Salida'), 'scene');
  expect(props.draft.virtualCamera).toEqual({ type: 'scene', id: 'A-scene' });
  expect(screen.getByLabelText('Escena')).toHaveDisplayValue('Escena');
  await userEvent.selectOptions(screen.getByLabelText('Salida'), 'source');
  expect(screen.getByLabelText('Fuente')).toHaveDisplayValue('Cámara');
  expect(props.draft.virtualCamera).toEqual({ type: 'source', id: 'cam' });
  await userEvent.selectOptions(screen.getByLabelText('Salida'), 'preview');
  expect(props.draft.virtualCamera).toEqual({ type: 'preview' });
  await userEvent.click(await screen.findByRole('button', { name: /Abrir Ajustes del Sistema/ }));
  expect(calls.some((c) => c.command === Command.OpenCameraExtensionSettings)).toBe(true);
});

test('scene and source outputs are only offered when there is one', async () => {
  backend('ready');
  const base = setup('A');
  const props = $state({
    draft: draftOf(base),
    collection: { ...base.scenes, scenes: [] },
  });
  render(AdvancedSection, { props });
  const options = [...(screen.getByLabelText('Salida') as HTMLSelectElement).options];
  expect(options.map((o) => o.value)).toEqual(['program', 'preview']);
});

test('the tunnel help lists the steps and opens the official links', async () => {
  const { calls } = fakeBackend({
    [Command.Plugins]: () => [],
    [Command.VirtualCameraStatus]: () => ({
      available: false,
      active: false,
      state: 'requiresSigning',
      output: { type: 'program' },
    }),
    [PluginCommand.OpenUrl]: () => null,
  });
  const base = setup('A');
  render(AdvancedSection, { props: { draft: draftOf(base), collection: base.scenes } });
  await userEvent.click(screen.getByRole('button', { name: 'Cómo configurarlo' }));
  const help = screen.getByRole('dialog', { name: 'Cómo configurarlo' });
  expect(help.querySelectorAll('li')).toHaveLength(3);
  await userEvent.click(screen.getByRole('button', { name: /Guía oficial/ }));
  expect(argsOf(calls, PluginCommand.OpenUrl)[0]).toMatchObject({
    url: expect.stringContaining('developers.cloudflare.com'),
  });
  await userEvent.click(document.body);
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});
