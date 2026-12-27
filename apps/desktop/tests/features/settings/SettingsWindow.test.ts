import { Command } from '$src/shared/ipc/Command';
import type { Operation } from '$src/shared/bindings/OperationMap';
import { fireEvent, render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SettingsWindow from '$src/features/settings/SettingsWindow.svelte';
import { loadPrefs, prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { SettingsSection } from '$src/features/settings/SettingsSection';
import { accounts } from '$src/features/streaming/accountStore.svelte';
import { openSettings, studio } from '$src/features/studio/studioStore.svelte';
import type { AppPrefs } from '$src/shared/bindings/AppPrefs';
import type { Destination } from '$src/shared/bindings/Destination';
import { at } from '$tests/support/at';
import { argsOf, type Call, DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';
import { destination, encoder, setup } from '$tests/support/fixtures';
import { PluginCommand } from '$tests/support/PluginCommand';
import { locale, setLocale } from '$src/shared/i18n/translator.svelte';
import { typeInto } from '$tests/support/typeInto';
import { View } from '$src/features/studio/View';

const kick = destination({ id: 'k1', platform: 'kick', name: 'Kick' });
const youtube = destination({ id: 'y1', platform: 'youtube', name: 'John Doe' });

function backend(destinations: Destination[] = []) {
  const stored = { ...DEFAULT_PREFS, destinations };
  prefs.value = stored;
  accounts.oauth = ['twitch', 'youtube', 'kick'];
  return fakeBackend({
    ['app_prefs']: () => stored,
    ['plugins']: () => [],
    ['set_stream_key']: () => null,
    ['connect_account']: () => ({
      ...stored,
      destinations: [...destinations, youtube],
    }),
    ['disconnect_account']: () => ({ ...stored, destinations: [] }),
  });
}

const saved = (calls: readonly Call[]) =>
  (argsOf(calls, 'set_app_prefs').at(-1)?.prefs as AppPrefs).destinations;

afterEach(() => openSettings(SettingsSection.General));

test('platforms connect by signing in or with a pasted key', async () => {
  const { calls } = backend();
  const onclose = vi.fn();
  render(SettingsWindow, { setup: setup('A'), onclose });
  await userEvent.click(screen.getByRole('button', { name: /Cuentas y destinos/ }));
  expect(screen.getByRole('button', { name: /Cuentas y destinos/ })).toHaveAttribute(
    'aria-current',
    'true',
  );
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Conectar' }), 0));
  expect(await screen.findByText('John Doe')).toBeInTheDocument();
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Usar clave de emisión' }), 0));
  await userEvent.type(screen.getByLabelText('Canal'), 'mi_canal');
  await userEvent.type(screen.getByLabelText('Clave de emisión'), 'live_123');
  await userEvent.click(screen.getByRole('button', { name: 'Guardar' }));
  expect(screen.getAllByRole('button', { name: 'Desconectar' })).toHaveLength(2);
  await userEvent.click(screen.getByRole('button', { name: 'Aceptar' }));
  const [, twitch] = saved(calls);
  expect(saved(calls)[0]).toEqual(youtube);
  expect(twitch).toMatchObject({ platform: 'twitch', channel: 'mi_canal' });
  expect(argsOf(calls, 'set_stream_key')[0]).toEqual({
    id: twitch?.id,
    key: 'live_123',
  });
  expect(onclose).toHaveBeenCalled();
});

test('custom destinations are added, edited and removed; platforms disconnect', async () => {
  const { calls } = backend([kick]);
  render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: /Cuentas y destinos/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Añadir destino' }));
  const save = screen.getByRole('button', { name: 'Guardar' });
  expect(save).toBeDisabled();
  await userEvent.type(screen.getByLabelText('Nombre'), 'Propio');
  await userEvent.type(screen.getByLabelText('Servidor'), 'rtmp://live.local/app');
  await userEvent.click(save);
  expect(screen.getByText('rtmp://live.local/app')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Editar' }));
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Cancelar' }), 0));
  await userEvent.click(screen.getByRole('button', { name: 'Editar' }));
  const name = screen.getByLabelText('Nombre');
  await userEvent.clear(name);
  await userEvent.type(name, 'Estudio');
  await userEvent.click(screen.getByRole('button', { name: 'Guardar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar' }));
  expect(saved(calls)).toMatchObject([kick, { name: 'Estudio' }]);
  await userEvent.click(screen.getByRole('button', { name: 'Eliminar destino' }));
  await userEvent.click(screen.getByRole('button', { name: 'Desconectar' }));
  expect(calls.some((c) => c.command === 'disconnect_account')).toBe(true);
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar' }));
  expect(saved(calls)).toEqual([]);
  const cleared = argsOf(calls, 'set_stream_key');
  expect(cleared).toContainEqual({ id: 'k1', key: '' });
});

test('a platform added with a key can still sign in', async () => {
  const keyed = { ...youtube, name: 'YouTube' };
  backend([keyed]);
  const { calls } = fakeBackend({
    ['connect_account']: () => ({ ...DEFAULT_PREFS, destinations: [youtube] }),
  });
  render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: /Cuentas y destinos/ }));
  const row = screen.getByText('YouTube', { selector: '.sub' }).closest('.card') as HTMLElement;
  await userEvent.click(within(row).getByRole('button', { name: 'Conectar' }));
  expect(argsOf(calls, 'connect_account')).toEqual([{ platform: 'youtube' }]);
  expect(await within(row).findByText('John Doe')).toBeInTheDocument();
});

test('cancel closes without saving', async () => {
  const { calls } = backend();
  const onclose = vi.fn();
  render(SettingsWindow, { setup: setup('A'), onclose });
  await userEvent.click(screen.getByRole('button', { name: 'Cancelar' }));
  expect(onclose).toHaveBeenCalled();
  expect(calls.map((c) => c.command)).toEqual(['default_hotkeys', 'app_prefs']);
});

test('hotkeys can be filtered, re-recorded, flagged, reset and applied', async () => {
  const defaults = setup('A').hotkeys;
  const { calls } = fakeBackend({
    ['default_hotkeys']: () => defaults,
    ['set_hotkeys']: (args) => ({ ...setup('A'), hotkeys: args.hotkeys }),
  });
  render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: /Atajos de teclado/ }));
  expect(screen.queryAllByRole('img', { name: /Coincide con/ })).toHaveLength(0);
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Audio' }), 1));
  expect(screen.queryByText('Transicionar a programa')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Todos' }));
  await userEvent.type(screen.getByLabelText('Buscar acción…'), 'grab');
  expect(screen.queryByText('Transicionar a programa')).not.toBeInTheDocument();
  await userEvent.clear(screen.getByLabelText('Buscar acción…'));
  await userEvent.click(screen.getByRole('button', { name: /Cambiar atajo de Transicionar/ }));
  expect(screen.getByText('Pulsa las teclas…')).toBeInTheDocument();
  expect(screen.getByRole('rowgroup', { name: 'Escenas y transiciones' })).toBeInTheDocument();
  await userEvent.keyboard('{Escape}');
  await userEvent.click(screen.getByRole('button', { name: /Cambiar atajo de Transicionar/ }));
  await userEvent.keyboard('{Shift}');
  await userEvent.keyboard('{Meta>}1{/Meta}');
  expect(
    screen.getByRole('img', { name: 'Coincide con Seleccionar escena · Escena' }),
  ).toBeInTheDocument();
  await userEvent.click(
    screen.getByRole('button', { name: /Cambiar atajo de Seleccionar escena/ }),
  );
  await userEvent.keyboard('{Alt>}5{/Alt}');
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar' }));
  const sent = argsOf(calls, 'set_hotkeys')[0]?.hotkeys;
  expect(sent).toContainEqual({
    target: { type: 'frontend', action: 'transition' },
    bindings: ['CmdOrCtrl+1'],
  });
  expect(sent).toContainEqual({
    target: { type: 'scene', scene: 'A-scene' },
    bindings: ['Alt+5'],
  });
  await userEvent.click(screen.getByRole('button', { name: 'Restablecer' }));
  expect(screen.getByText('Space')).toBeInTheDocument();
});

test('the virtual camera output is saved on apply only when it changed', async () => {
  const { calls } = fakeBackend({
    ['plugins']: () => [],
    ['set_virtual_camera_output']: (args) => ({ ...setup('A'), virtualCamera: args.output }),
  });
  render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: /Avanzado/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar' }));
  expect(calls.some((c) => c.command === 'set_virtual_camera_output')).toBe(false);
  await userEvent.selectOptions(await screen.findByLabelText('Salida'), 'preview');
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar' }));
  expect(argsOf(calls, 'set_virtual_camera_output')).toEqual([{ output: { type: 'preview' } }]);
});

test('a color change alone is saved with the video settings', async () => {
  const original = setup('A');
  const { calls } = fakeBackend({
    ['plugins']: () => [],
    ['set_output']: (args) => ({ ...original, ...args }),
  });
  render(SettingsWindow, { setup: original, onclose: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: /Avanzado/ }));
  await userEvent.selectOptions(await screen.findByLabelText('Formato de color'), 'p010');
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar' }));
  const output = argsOf(calls, 'set_output').at(-1);
  expect(output?.video).toEqual({
    ...original.video,
    color: { ...original.video.color, format: 'p010' },
  });
  expect(original.video.color.format).toBe('nv12');
});

test('a platform without sign-in connects with its key, opened straight from the panel', async () => {
  backend();
  accounts.oauth = [];
  openSettings(SettingsSection.Accounts, 'kick');
  render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  expect(screen.getByLabelText('Clave de emisión')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Usar clave de emisión' })).not.toBeInTheDocument();
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Cancelar' }), 0));
  expect(screen.queryByLabelText('Clave de emisión')).not.toBeInTheDocument();
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Conectar' }), 0));
  expect(screen.getByLabelText('Clave de emisión')).toBeInTheDocument();
});

test('each platform says where its stream key is and opens the official help', async () => {
  backend();
  const { calls } = fakeBackend({ [PluginCommand.OpenUrl]: () => null });
  render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: /Cuentas y destinos/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Dónde está la clave de YouTube' }));
  const help = screen.getByRole('dialog', { name: 'Dónde está la clave de YouTube' });
  expect(help).toHaveTextContent(
    'YouTube Studio › Emitir en directo › Transmitir › Clave de transmisión',
  );
  await userEvent.click(within(help).getByRole('button', { name: 'Ayuda oficial' }));
  expect(argsOf(calls, PluginCommand.OpenUrl)[0]).toMatchObject({
    url: 'https://support.google.com/youtube/answer/2907883',
  });
});

function sectionsBackend() {
  return fakeBackend({
    ['set_output']: (args) => ({ ...setup('A'), ...args }),
    ['set_tunnel_token']: () => null,
    ['open_logs']: () => null,
    ['plugins']: () => ['auto'],
    ['reload_plugins']: () => ['auto', 'chapters'],
    ['open_plugins']: () => null,
    ['set_remote_password']: () => null,
    [Command.RemoteConnection]: () => ({
      url: 'ws://10.0.0.2:4455/',
      qr: 'data:image/svg+xml;utf8,<svg/>',
    }),
    ['recordings_storage']: () => ({ freeBytes: 412 * 1024 ** 3, totalBytes: 1024 ** 4 }),
    [PluginCommand.DialogOpen]: () => '/Volumes/Media/Rollive',
  });
}

const nav = (name: RegExp) => userEvent.click(screen.getByRole('button', { name }));
const lastArgs = (calls: readonly Call[], command: Operation | PluginCommand) =>
  argsOf(calls, command).at(-1);

// Drives every settings section through real typing, which is slow under parallel load.
test('every section edits its settings and apply saves them', async () => {
  const { calls } = sectionsBackend();
  render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  await userEvent.selectOptions(await screen.findByLabelText('Idioma'), 'en');
  await nav(/Salida/);
  await typeInto('Bitrate', '8000');
  await typeInto('Umbral de descarte P', '1200');
  await userEvent.click(screen.getByRole('button', { name: /Grabación/ }));
  await userEvent.click(screen.getByRole('button', { name: /Elegir/ }));
  await userEvent.click(screen.getByRole('checkbox', { name: 'Pista 2' }));
  await userEvent.click(screen.getByRole('radio', { name: 'Tamaño' }));
  await typeInto('Tamaño de parte', '4096');
  await userEvent.click(screen.getByRole('radio', { name: 'Tiempo' }));
  await typeInto('Duración de parte', '60');
  await userEvent.click(screen.getByRole('switch', { name: /ISO/ }));
  await userEvent.click(screen.getAllByRole('button', { name: /^Audio$/ })[1] as HTMLElement);
  await userEvent.selectOptions(screen.getByLabelText('Bitrate de audio en grabación'), '320');
  await userEvent.selectOptions(screen.getByLabelText('Bitrate de audio en emisión'), '128');
  await userEvent.click(screen.getByRole('button', { name: /Repetición/ }));
  await userEvent.click(screen.getByRole('switch', { name: 'Búfer de repetición' }));
  await typeInto('Duración', '60');
  await userEvent.click(screen.getByRole('button', { name: /Grabación/ }));
  expect(await screen.findByText(/412.*GB/)).toBeInTheDocument();
  await userEvent.click(screen.getAllByRole('button', { name: /^Audio$/ })[0] as HTMLElement);
  await userEvent.selectOptions(
    await screen.findByRole('combobox', { name: 'Dispositivo de monitoreo' }),
    'airpods',
  );
  await userEvent.click(screen.getByRole('radio', { name: 'Pico real' }));
  await userEvent.selectOptions(screen.getByLabelText('Decaimiento del medidor'), 'slow');
  await userEvent.click(screen.getByRole('switch', { name: 'Búfer de baja latencia' }));
  await nav(/Vídeo/);
  await userEvent.click(
    screen.getByRole('button', { name: 'Resoluciones comunes · Resolución base (lienzo)' }),
  );
  await userEvent.click(screen.getByRole('menuitemcheckbox', { name: '1280×720' }));
  await userEvent.selectOptions(await screen.findByLabelText('Común'), '30/1');
  await nav(/Accesibilidad/);
  const ui = screen.getByRole('slider', { name: 'Tamaño de la interfaz' });
  fireEvent.input(ui, { target: { value: '1.25' } });
  fireEvent.change(ui, { target: { value: '1.25' } });
  const chat = screen.getByRole('slider', { name: 'Tamaño del chat' });
  fireEvent.change(chat, { target: { value: '1.5' } });
  await userEvent.click(screen.getByRole('switch', { name: 'Alto contraste' }));
  await nav(/Avanzado/);
  await userEvent.click(screen.getByRole('switch', { name: 'Habilitar servidor' }));
  const port = screen.getByLabelText('Puerto');
  await userEvent.clear(port);
  await userEvent.type(port, '4460');
  port.blur();
  await userEvent.type(screen.getByLabelText('Contraseña'), 'clave');
  await userEvent.click(screen.getByRole('button', { name: /Mostrar QR/ }));
  expect(screen.getByText('ws://10.0.0.2:4455/')).toBeInTheDocument();
  await userEvent.type(screen.getByLabelText('Dominio fijo'), 'estudio.ejemplo.com');
  await userEvent.type(screen.getByLabelText('Token del túnel'), 'secreto');
  expect(await screen.findByText('1')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: /Recargar/ }));
  expect(screen.getByText('2')).toBeInTheDocument();
  await userEvent.click(screen.getAllByRole('button', { name: /Abrir/ })[0] as HTMLElement);
  expect(calls.some((c) => c.command === 'open_plugins')).toBe(true);
  await userEvent.selectOptions(screen.getByLabelText('Nivel de log'), 'debug');
  await userEvent.click(screen.getAllByRole('button', { name: /Abrir/ })[1] as HTMLElement);
  expect(calls.some((c) => c.command === 'open_logs')).toBe(true);
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar' }));
  expect(lastArgs(calls, 'set_app_prefs')).toEqual({
    prefs: {
      ...DEFAULT_PREFS,
      locale: 'en',
      guestDomain: 'estudio.ejemplo.com',
      logLevel: 'debug',
      monitorDevice: 'airpods',
      remote: { enabled: true, port: 4460 },
      accessibility: {
        ...DEFAULT_PREFS.accessibility,
        uiScale: 1.25,
        chatScale: 1.5,
        highContrast: true,
      },
    },
  });
  const original = setup('A');
  expect(lastArgs(calls, 'set_output')).toEqual({
    video: {
      ...original.video,
      baseWidth: 1280,
      baseHeight: 720,
      frameRate: { num: 30, den: 1 },
    },
    recording: {
      ...original.recording,
      folder: '/Volumes/Media/Rollive',
      audioKbps: 320,
      splitMinutes: 60,
      splitMegabytes: 0,
      iso: true,
      replay: { ...original.recording.replay, enabled: true, seconds: 60 },
      tracks: 0b11,
    },
    stream: {
      ...original.stream,
      encoder: { ...encoder, bitrateKbps: 8000 },
      audioKbps: 128,
      dropThresholdMs: 700,
      pframeDropThresholdMs: 1200,
    },
    audio: { lowLatency: true, peakMeter: 'truePeak', meterDecay: 'slow' },
  });
  expect(lastArgs(calls, 'set_tunnel_token')).toEqual({ token: 'secreto' });
  expect(lastArgs(calls, 'set_remote_password')).toEqual({ password: 'clave' });
  setLocale('es');
}, 20_000);

test('record setups only show the recording tab; prefs load at startup', async () => {
  fakeBackend({
    ['app_prefs']: () => ({ ...DEFAULT_PREFS, locale: 'en', studioMode: true }),
    ['recordings_storage']: () => ({ freeBytes: 0, totalBytes: 0 }),
  });
  await loadPrefs();
  expect(locale()).toBe('en');
  expect(studio.studioMode).toBe(true);
  setLocale('es');
  render(SettingsWindow, { setup: setup('A', 'record'), onclose: vi.fn() });
  await nav(/Salida/);
  expect(screen.queryByRole('button', { name: /^Emisión/ })).not.toBeInTheDocument();
  await userEvent.type(screen.getByLabelText('Buscar ajuste…'), 'víd');
  expect(screen.queryByRole('button', { name: /Salida/ })).not.toBeInTheDocument();
  await userEvent.clear(screen.getByLabelText('Buscar ajuste…'));
});

test('settings opens the wizard', async () => {
  render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: 'Asistente de autoconfiguración' }));
  expect(studio.view).toBe(View.Wizard);
});

test('every settings row and group has its icon', async () => {
  backend();
  const { container } = render(SettingsWindow, { setup: setup('A'), onclose: vi.fn() });
  const missing = () =>
    [...container.querySelectorAll('.row.setting, .group > header, div.slider')]
      .filter((row) => !row.querySelector('svg, img'))
      .map((row) => row.textContent.trim());
  const pages = ['General', 'Salida', 'Audio', 'Vídeo', 'Accesibilidad', 'Avanzado'];
  for (const page of pages) {
    const [section] = screen.getAllByRole('button', { name: page });
    if (section) await userEvent.click(section);
    expect(container.querySelector('.row.setting')).not.toBeNull();
    expect(missing()).toEqual([]);
    for (const tab of screen.queryAllByRole('tab')) {
      await userEvent.click(tab);
      expect(missing()).toEqual([]);
    }
  }
});
