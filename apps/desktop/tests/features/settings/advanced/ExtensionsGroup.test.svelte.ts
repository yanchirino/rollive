import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ExtensionsGroup from '$src/features/settings/advanced/ExtensionsGroup.svelte';
import { installed, loadExtensions } from '$src/features/extensions/extensionsStore.svelte';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { GRADIENT, INVERT } from '$tests/support/manifests';

afterEach(() => {
  installed.list = [];
});

test('an empty list shows a placeholder and installs a picked file', async () => {
  let list: (typeof GRADIENT)[] = [];
  const { calls } = fakeBackend({
    ['extensions']: () => list,
    [PluginCommand.DialogOpen]: () => '/ext/gradient.wat',
    ['install_extension']: () => {
      list = [GRADIENT];
      return GRADIENT;
    },
  });
  const props = $state({ disabled: [] as string[] });
  render(ExtensionsGroup, { props });
  expect(screen.getByText('Sin extensiones')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: /Añadir extensión/ }));
  expect(calls).toContainEqual({
    command: 'install_extension',
    args: { path: '/ext/gradient.wat' },
  });
  expect(await screen.findByText('Degradado')).toBeInTheDocument();
  expect(screen.getByText('Fuente')).toBeInTheDocument();
});

test('a rejected file is reported', async () => {
  fakeBackend({
    ['extensions']: () => [],
    [PluginCommand.DialogOpen]: () => '/ext/bad.wasm',
    ['install_extension']: () => {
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
    ['extensions']: () => list,
    [PluginCommand.DialogOpen]: () => null,
    ['remove_extension']: () => {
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
    command: 'remove_extension',
    args: { id: 'rollive.invert' },
  });
  await waitFor(() => expect(screen.queryByText('Invertir')).toBeNull());
  expect(props.disabled).toEqual(['rollive.gradient']);
  await userEvent.click(screen.getByRole('button', { name: /Añadir extensión/ }));
  expect(argsOf(calls, 'install_extension')).toEqual([]);
});
