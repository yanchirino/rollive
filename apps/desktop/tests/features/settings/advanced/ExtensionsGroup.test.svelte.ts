import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ExtensionsGroup from '$src/features/settings/advanced/ExtensionsGroup.svelte';
import { installed, loadExtensions } from '$src/features/extensions/extensionsStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { GRADIENT, INVERT } from '$tests/support/manifests';

afterEach(() => {
  installed.list = [];
});

test('an empty list shows a placeholder and installs a picked file', async () => {
  let list: (typeof GRADIENT)[] = [];
  const { calls } = fakeBackend({
    [Command.Extensions]: () => list,
    [PluginCommand.DialogOpen]: () => '/ext/gradient.wat',
    [Command.InstallExtension]: () => {
      list = [GRADIENT];
      return GRADIENT;
    },
  });
  const props = $state({ disabled: [] as string[] });
  render(ExtensionsGroup, { props });
  expect(screen.getByText('Sin extensiones')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: /Añadir extensión/ }));
  expect(calls).toContainEqual({
    command: Command.InstallExtension,
    args: { path: '/ext/gradient.wat' },
  });
  expect(await screen.findByText('Degradado')).toBeInTheDocument();
  expect(screen.getByText('Fuente')).toBeInTheDocument();
});

test('a rejected file is reported', async () => {
  fakeBackend({
    [Command.Extensions]: () => [],
    [PluginCommand.DialogOpen]: () => '/ext/bad.wasm',
    [Command.InstallExtension]: () => {
      throw new Error('missing export');
    },
  });
  render(ExtensionsGroup, { props: { disabled: [] } });
  await userEvent.click(screen.getByRole('button', { name: /Añadir extensión/ }));
  expect(await screen.findByText('Archivo no válido')).toBeInTheDocument();
});

test('extensions are switched off and removed', async () => {
  let list = [GRADIENT, INVERT];
  const { calls } = fakeBackend({
    [Command.Extensions]: () => list,
    [PluginCommand.DialogOpen]: () => null,
    [Command.RemoveExtension]: () => {
      list = [GRADIENT];
      return null;
    },
  });
  await loadExtensions();
  const props = $state({ disabled: ['rollive.invert'] });
  render(ExtensionsGroup, { props });
  const switches = screen.getAllByRole('switch', { name: 'Activada' });
  expect(switches[1]).toHaveAttribute('aria-checked', 'false');
  await userEvent.click(switches[0] as HTMLElement);
  expect(props.disabled).toEqual(['rollive.invert', 'rollive.gradient']);
  await userEvent.click(switches[1] as HTMLElement);
  expect(props.disabled).toEqual(['rollive.gradient']);
  await userEvent.click(screen.getAllByRole('button', { name: 'Quitar' })[1] as HTMLElement);
  expect(calls).toContainEqual({
    command: Command.RemoveExtension,
    args: { id: 'rollive.invert' },
  });
  await waitFor(() => expect(screen.queryByText('Invertir')).toBeNull());
  expect(props.disabled).toEqual(['rollive.gradient']);
  await userEvent.click(screen.getByRole('button', { name: /Añadir extensión/ }));
  expect(argsOf(calls, Command.InstallExtension)).toEqual([]);
});
