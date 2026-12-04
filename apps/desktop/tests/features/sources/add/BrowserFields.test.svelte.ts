import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import BrowserFields from '$src/features/sources/add/BrowserFields.svelte';
import { BROWSER_DEFAULTS } from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';
import { typeInto } from '$tests/support/typeInto';

test('a build without the browser says so and still edits the page settings', async () => {
  fakeBackend({
    [Command.BrowserAvailable]: () => false,
    [PluginCommand.DialogOpen]: () => '/p.html',
  });
  const props = $state({ browser: structuredClone(BROWSER_DEFAULTS) });
  render(BrowserFields, { props });
  expect(await screen.findByText('Navegador no disponible en esta versión')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('switch', { name: 'Archivo local' }));
  await userEvent.click(screen.getByRole('button', { name: 'Examinar' }));
  await typeInto('Ancho', '9000');
  expect(screen.queryByRole('spinbutton', { name: 'FPS' })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('switch', { name: 'FPS personalizado' }));
  await typeInto('FPS', '0');
  await userEvent.selectOptions(screen.getByLabelText('Permisos de la página'), 'basic');
  await userEvent.clear(screen.getByRole('textbox', { name: 'CSS personalizado' }));
  await userEvent.type(screen.getByRole('textbox', { name: 'CSS personalizado' }), 'p');
  for (const name of [
    'Apagar cuando no se vea',
    'Refrescar al activarse',
    'Controlar audio desde Rollive',
  ]) {
    await userEvent.click(screen.getByRole('switch', { name }));
  }
  expect(props.browser).toMatchObject({
    input: { type: 'localFile', path: '/p.html' },
    width: 8192,
    fps: 1,
    customFps: true,
    pagePermissions: 'basic',
    css: 'p',
    shutdownWhenHidden: true,
    refreshWhenActive: true,
    rerouteAudio: true,
  });
  await userEvent.click(screen.getByRole('switch', { name: 'Archivo local' }));
  expect(props.browser.input).toEqual({ type: 'url', url: '' });
});
