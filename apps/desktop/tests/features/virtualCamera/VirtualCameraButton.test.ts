import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import VirtualCameraButton from '$src/features/virtualCamera/VirtualCameraButton.svelte';
import { camera } from '$src/features/virtualCamera/virtualCameraStore.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import type { VirtualCameraStatus } from '$src/shared/bindings/VirtualCameraStatus';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';
import { setup } from '$tests/support/fixtures';
import { source } from '$tests/support/source';
import { READY_CAMERA, UNAVAILABLE_CAMERA } from '$tests/support/statuses';

function collection() {
  const base = setup('A', 'call');
  return {
    ...base.scenes,
    sources: [source('cam', 'Cámara', { type: 'color', rgba: 0, width: 1920, height: 1080 })],
  };
}

async function enabled(name: string | RegExp) {
  await vi.waitFor(() => expect(screen.getByRole('button', { name })).toBeEnabled());
  return screen.getByRole('button', { name });
}

afterEach(() => {
  camera.status = UNAVAILABLE_CAMERA;
  camera.starting = false;
});

test('stays disabled with the reason until the extension can run', async () => {
  fakeBackend({
    [Command.VirtualCameraStatus]: () => ({
      ...READY_CAMERA,
      available: false,
      state: 'requiresSigning',
    }),
  });
  render(VirtualCameraButton, { collection: collection() });
  await vi.waitFor(() =>
    expect(screen.getByRole('tooltip', { hidden: true })).toHaveTextContent('Requiere firma'),
  );
  expect(screen.getByRole('button', { name: /Cámara virtual/ })).toBeDisabled();
  expect(screen.getByRole('button', { name: 'Salida' })).toBeDisabled();
});

test('starts, shows the starting state and stops', async () => {
  let resolve: (status: VirtualCameraStatus) => void = () => undefined;
  const { calls } = fakeBackend({
    [Command.VirtualCameraStatus]: () => READY_CAMERA,
    [Command.StartVirtualCamera]: () =>
      new Promise<VirtualCameraStatus>((done) => (resolve = done)),
    [Command.StopVirtualCamera]: () => READY_CAMERA,
  });
  render(VirtualCameraButton, { collection: collection() });
  await userEvent.click(await enabled(/Cámara virtual/));
  expect(await screen.findByRole('button', { name: /Iniciando/ })).toBeDisabled();
  resolve({ ...READY_CAMERA, active: true, state: 'active' });
  const active = await screen.findByRole('button', { name: /Cámara virtual/, pressed: true });
  await userEvent.click(active);
  expect(calls.some((c) => c.command === Command.StopVirtualCamera)).toBe(true);
  expect(await screen.findByRole('button', { name: /Cámara virtual/, pressed: false })).toBe(
    active,
  );
});

test('the output menu picks program, preview, a scene or a source', async () => {
  const chosen = setup('A', 'call');
  const { calls } = fakeBackend({
    [Command.VirtualCameraStatus]: () => READY_CAMERA,
    [Command.SetVirtualCameraOutput]: (args) => ({ ...chosen, virtualCamera: args.output }),
  });
  render(VirtualCameraButton, { collection: collection() });
  const more = await enabled('Salida');
  await userEvent.click(more);
  expect(screen.getByRole('menuitemcheckbox', { name: 'Programa' })).toBeChecked();
  await userEvent.click(screen.getByRole('menuitemcheckbox', { name: 'Vista previa' }));
  expect(calls.at(-1)?.args).toEqual({ output: { type: 'preview' } });
  await userEvent.click(more);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Escena' }));
  await userEvent.click(screen.getByRole('menuitemcheckbox', { name: 'Escena' }));
  expect(calls.at(-1)?.args).toEqual({ output: { type: 'scene', id: 'A-scene' } });
  await userEvent.click(more);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Fuente' }));
  await userEvent.click(screen.getByRole('menuitemcheckbox', { name: 'Cámara' }));
  expect(calls.at(-1)?.args).toEqual({ output: { type: 'source', id: 'cam' } });
  expect(setups.active?.virtualCamera).toEqual({ type: 'source', id: 'cam' });
  await userEvent.click(more);
  await userEvent.click(document.body);
  expect(screen.queryByRole('menu')).not.toBeInTheDocument();
});
