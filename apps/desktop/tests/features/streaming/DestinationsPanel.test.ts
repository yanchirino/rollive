import { openChats } from '$tests/support/chatAccounts';
import type { Operation } from '$src/shared/bindings/OperationMap';
import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { chat } from '$src/features/chat/chatStore.svelte';
import { prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import { SettingsSection } from '$src/features/settings/SettingsSection';
import DestinationsPanel from '$src/features/streaming/DestinationsPanel.svelte';
import { accounts } from '$src/features/streaming/accountStore.svelte';
import { broadcast, refreshLive } from '$src/features/streaming/broadcastStore.svelte';
import { streaming, watchStreaming } from '$src/features/streaming/streamingStore.svelte';
import { View } from '$src/features/studio/View';
import { closeView, studio } from '$src/features/studio/studioStore.svelte';
import type { BroadcastInfo } from '$src/shared/bindings/BroadcastInfo';
import type { Destination } from '$src/shared/bindings/Destination';
import type { LiveStage } from '$src/shared/bindings/LiveStage';
import type { Setup } from '$src/shared/bindings/Setup';
import { argsOf, DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';
import { verticalSetup } from '$tests/support/collection';
import { destination, setup } from '$tests/support/fixtures';
import { IDLE_STREAMING } from '$tests/support/statuses';

const twitch = destination({ id: 'tw', platform: 'twitch', name: 'janedoe' });
const kick = destination({ id: 'kk', platform: 'kick', name: 'janedoe' });
const home = destination({ id: 'home', platform: 'custom', name: 'Casa' });
const whip = destination({ id: 'whip', platform: 'custom', name: 'Sala', protocol: 'whip' });
const justChatting = { platform: 'twitch' as const, id: '509658', name: 'Just Chatting' };

function mount(all: Destination[], on: string[], live = false) {
  const current: Setup = { ...setup('A'), destinations: on };
  const backend = fakeBackend({
    ['streaming_status']: () => ({ ...IDLE_STREAMING, active: live }),
    ['set_streamed_destinations']: (args) => ({
      ...current,
      destinations: args.destinations,
    }),
    set_broadcast: (args) => ({ ...current, broadcast: args.broadcast }),
    ['connect_account']: () => ({ ...DEFAULT_PREFS, destinations: [...all, kick] }),
    ['chat_accounts']: () => openChats('twitch', 'kick'),
    ['search_categories']: () => [justChatting],
  });
  prefs.value = { ...DEFAULT_PREFS, destinations: all };
  setups.active = current;
  render(DestinationsPanel, { setup: current, all });
  const sent = (command: Operation) => argsOf(backend.calls, command);
  return sent;
}

beforeEach(() => {
  closeView();
  Object.assign(streaming, IDLE_STREAMING);
  chat.accounts = openChats('twitch');
  broadcast.failed = [];
  broadcast.live = [];
  accounts.oauth = ['twitch', 'youtube', 'kick'];
  accounts.failed = null;
});

test('every platform is listed; unconnected ones offer to connect and join the setup', async () => {
  const sent = mount([twitch, home], ['tw']);
  const row = screen.getByText('Kick').closest('li') as HTMLElement;
  await userEvent.click(within(row).getByRole('button', { name: 'Conectar' }));
  await vi.waitFor(() =>
    expect(sent('set_streamed_destinations').at(-1)).toEqual({ destinations: ['tw', 'kk'] }),
  );
  expect(prefs.value?.destinations.map((d) => d.id)).toEqual(['tw', 'home', 'kk']);
  expect(screen.getAllByRole('switch')).toHaveLength(2);
});

test('YouTube leads the platforms and upcoming ones are listed without actions', () => {
  mount([twitch], ['tw']);
  const names = screen.getAllByRole('listitem').map((li) => li.textContent ?? '');
  expect(names.findIndex((n) => n.includes('YouTube'))).toBeLessThan(
    names.findIndex((n) => n.includes('Twitch')),
  );
  const upcoming = screen.getByRole('list', { name: 'Próximamente' });
  const soon = within(upcoming).getAllByRole('listitem');
  expect(soon).toHaveLength(7);
  expect(soon[0]).toHaveTextContent('Instagram');
  expect(within(upcoming).queryByRole('button')).toBeNull();
});

test('toggles pick destinations and the title and category are saved', async () => {
  const sent = mount([twitch, home], ['tw']);
  await userEvent.click(screen.getByRole('switch', { name: 'Emitir a janedoe' }));
  expect(sent('set_streamed_destinations').at(-1)).toEqual({ destinations: [] });
  const title = screen.getByLabelText('Título de la emisión');
  await userEvent.type(title, 'Ep. 42');
  title.blur();
  await vi.waitFor(() =>
    expect((sent('set_broadcast').at(-1)?.broadcast as BroadcastInfo).title).toBe('Ep. 42'),
  );
  expect(screen.getByText('6 / 100')).toBeInTheDocument();
  expect(title).toHaveAttribute('maxlength', '100');
  await userEvent.click(screen.getByRole('button', { name: 'Opciones de Twitch' }));
  await userEvent.click(screen.getByRole('button', { name: 'Categoría en Twitch' }));
  expect(screen.queryByText('Buscando…')).toBeNull();
  await userEvent.type(screen.getByLabelText('Buscar categoría'), 'just');
  expect(screen.getByText('Buscando…')).toBeInTheDocument();
  await userEvent.click(await screen.findByRole('option', { name: 'Just Chatting' }));
  await vi.waitFor(() =>
    expect((sent('set_broadcast').at(-1)?.broadcast as BroadcastInfo).categories).toEqual([
      justChatting,
    ]),
  );
  await userEvent.click(screen.getByRole('button', { name: 'Categoría en Twitch' }));
  await userEvent.click(screen.getByRole('option', { name: 'Sin categoría' }));
  await vi.waitFor(() =>
    expect((sent('set_broadcast').at(-1)?.broadcast as BroadcastInfo).categories).toEqual([]),
  );
  await userEvent.click(screen.getByRole('button', { name: 'Destino personalizado' }));
  expect(studio.view).toBe(View.Settings);
  expect(studio.settingsSection).toBe(SettingsSection.Accounts);
});

test('while live: link state, rejected platforms, apply and no WHIP without Opus', async () => {
  const links = [{ id: 'tw', state: 'live', bytesSent: 2048, droppedPackets: 0, attempt: 1 }];
  const sent = mount([twitch, whip], ['tw'], true);
  fakeBackend({
    ['streaming_status']: () => ({ ...IDLE_STREAMING, active: true, startedAt: 1, links }),
    ['apply_broadcast']: () => [{ platform: 'twitch', reason: 'refused' }],
  });
  await watchStreaming();
  expect(await screen.findByText('2.0 KB')).toBeInTheDocument();
  expect(screen.getByRole('switch', { name: 'Emitir a Sala' })).toBeDisabled();
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar título y categoría' }));
  await vi.waitFor(() =>
    expect(broadcast.failed).toEqual([{ platform: 'twitch', reason: 'refused' }]),
  );
  expect(sent('set_streamed_destinations')).toEqual([]);
  broadcast.failed = [{ platform: 'twitch', reason: 'quotaExceeded' }];
  expect(await screen.findByText('Cuota diaria agotada')).toBeInTheDocument();
});

test('without sign-in for the platform, connect opens its stream key editor', async () => {
  accounts.oauth = [];
  const sent = mount([twitch], ['tw']);
  const row = screen.getByText('Kick').closest('li') as HTMLElement;
  await userEvent.click(within(row).getByRole('button', { name: 'Conectar' }));
  expect(sent('connect_account')).toEqual([]);
  expect(studio.view).toBe(View.Settings);
  expect(studio.settingsSection).toBe(SettingsSection.Accounts);
  expect(studio.settingsPlatform).toBe('kick');
});

test('category search reports empty and failed results', async () => {
  mount([twitch], ['tw']);
  fakeBackend({ ['search_categories']: () => [] });
  await userEvent.click(screen.getByRole('button', { name: 'Opciones de Twitch' }));
  await userEvent.click(screen.getByRole('button', { name: 'Categoría en Twitch' }));
  const search = screen.getByPlaceholderText('Buscar categoría');
  await userEvent.type(search, 'zzz');
  expect(await screen.findByText('Sin resultados')).toBeInTheDocument();
  fakeBackend({
    ['search_categories']: () => {
      throw new Error('offline');
    },
  });
  await userEvent.type(search, 'z');
  expect(await screen.findByText('No se pudo buscar')).toBeInTheDocument();
});

test('a failed sign-in says so on its row', async () => {
  mount([twitch], ['tw']);
  fakeBackend({
    ['connect_account']: () => {
      throw new Error('denied');
    },
  });
  const row = screen.getByText('Kick').closest('li') as HTMLElement;
  await userEvent.click(within(row).getByRole('button', { name: 'Conectar' }));
  expect(await within(row).findByText('No se pudo conectar')).toBeInTheDocument();
});

test('YouTube broadcasts start private and the visibility is saved', async () => {
  chat.accounts = openChats('youtube');
  const youtube = destination({ id: 'yt', platform: 'youtube', name: 'janedoe' });
  const sent = mount([youtube], ['yt']);
  expect(screen.getByText('Privada')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Opciones de YouTube' }));
  const privacy = screen.getByRole('radiogroup', { name: 'Visibilidad' });
  expect(within(privacy).getByRole('radio', { name: 'Privada' })).toBeChecked();
  await userEvent.click(within(privacy).getByRole('radio', { name: 'Oculta' }));
  expect((sent('set_broadcast').at(-1)?.broadcast as BroadcastInfo).privacy).toBe('unlisted');
  await userEvent.click(screen.getByRole('button', { name: 'Categoría en YouTube' }));
  expect(await screen.findByRole('option', { name: 'Just Chatting' })).toBeInTheDocument();
  expect(sent('search_categories').at(-1)).toEqual({ platform: 'youtube', query: '' });
  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('with stream keys only, rows show the channel and nothing that needs an account', () => {
  chat.accounts = [];
  const youtube = destination({ id: 'yt', platform: 'youtube', name: 'YouTube' });
  const keyed = { ...twitch, name: 'Twitch', channel: 'testaccountych' };
  mount([keyed, youtube], ['tw', 'yt'], true);
  expect(screen.getByText('Twitch · testaccountych')).toBeInTheDocument();
  expect(screen.getByText('YouTube', { selector: '.name' })).toBeInTheDocument();
  expect(screen.queryByLabelText('Título de la emisión')).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Opciones de YouTube' })).toBeNull();
  expect(screen.queryByRole('button', { name: 'Aplicar título y categoría' })).toBeNull();
});

test('YouTube options are saved and locked once live', async () => {
  chat.accounts = openChats('youtube');
  const youtube = destination({ id: 'yt', platform: 'youtube', name: 'janedoe' });
  const sent = mount([youtube], ['yt']);
  await userEvent.click(screen.getByRole('button', { name: 'Opciones de YouTube' }));
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Latencia' }), 'ultraLow');
  await vi.waitFor(() =>
    expect((sent('set_broadcast').at(-1)?.broadcast as BroadcastInfo).youtube.latency).toBe(
      'ultraLow',
    ),
  );
  await userEvent.click(screen.getByRole('switch', { name: 'DVR' }));
  expect((sent('set_broadcast').at(-1)?.broadcast as BroadcastInfo).youtube.dvr).toBe(false);
  const codes = screen.getByLabelText('Códigos de país (ES, MX)');
  await userEvent.type(codes, 'es, mx, xyz, es');
  codes.blur();
  await vi.waitFor(() =>
    expect((sent('set_broadcast').at(-1)?.broadcast as BroadcastInfo).youtube.regions).toEqual([
      'ES',
      'MX',
    ]),
  );
});

test('platform stages come from their APIs and a preview goes live', async () => {
  chat.accounts = openChats('youtube', 'twitch');
  const youtube = destination({ id: 'yt', platform: 'youtube', name: 'janedoe' });
  let stage: LiveStage = 'preview';
  const backend = fakeBackend({
    ['streaming_status']: () => ({ ...IDLE_STREAMING, active: true }),
    ['go_live_broadcast']: () => {
      stage = 'live';
      return null;
    },
    ['live_status']: () => [
      {
        platform: 'youtube',
        status: {
          stage,
          viewers: 128n,
          health: 'ok',
          issues: [{ severity: 'warning', reason: 'Bitrate bajo', description: 'Sube el bitrate' }],
        },
      },
      {
        platform: 'twitch',
        status: { stage: 'offline', viewers: null, health: null, issues: [] },
      },
    ],
  });
  await watchStreaming();
  await refreshLive();
  render(DestinationsPanel, {
    setup: { ...setup('A'), destinations: ['yt', 'tw'] },
    all: [youtube, twitch],
  });
  expect(screen.getByText('Vista previa')).toBeInTheDocument();
  expect(screen.getByText('Sin emitir')).toBeInTheDocument();
  expect(screen.getByText('Aviso')).toBeInTheDocument();
  expect(screen.getByText('Sube el bitrate')).toBeInTheDocument();
  expect(screen.queryByText(/espectadores/)).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: 'Pasar a directo' }));
  expect(argsOf(backend.calls, 'go_live_broadcast')).toHaveLength(1);
  expect(await screen.findByText('En directo')).toBeInTheDocument();
  expect(screen.getByText('128 espectadores')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Pasar a directo' })).toBeNull();
});

test('YouTube without a signal says so', async () => {
  chat.accounts = openChats('youtube');
  const youtube = destination({ id: 'yt', platform: 'youtube', name: 'janedoe' });
  fakeBackend({
    ['streaming_status']: () => ({ ...IDLE_STREAMING, active: true }),
    ['live_status']: () => [
      {
        platform: 'youtube',
        status: { stage: 'waiting', viewers: null, health: 'noData', issues: [] },
      },
    ],
  });
  await watchStreaming();
  await refreshLive();
  render(DestinationsPanel, { setup: { ...setup('A'), destinations: ['yt'] }, all: [youtube] });
  expect(screen.getByText('Esperando señal')).toBeInTheDocument();
  expect(screen.getByText('YouTube no recibe datos')).toBeInTheDocument();
});

test('quick consecutive toggles each build on the previous saved state', async () => {
  const sent = mount([twitch, kick], ['tw', 'kk']);
  const switches = screen.getAllByRole('switch', { name: 'Emitir a janedoe' });
  await Promise.all(switches.map((toggle) => userEvent.click(toggle)));
  await vi.waitFor(() =>
    expect(sent('set_streamed_destinations').at(-1)).toEqual({ destinations: [] }),
  );
});

test('each destination picks the canvas it gets while there are two', async () => {
  const current: Setup = { ...verticalSetup(), verticalDestinations: ['tw'] };
  const { calls } = fakeBackend({
    ['streaming_status']: () => IDLE_STREAMING,
    ['set_vertical_destinations']: (args) => ({
      ...current,
      verticalDestinations: args.destinations,
    }),
  });
  setups.active = current;
  render(DestinationsPanel, { setup: current, all: [twitch, home] });
  const picker = (name: string) => within(screen.getByRole('radiogroup', { name }));
  expect(
    picker('Formato de transmisión de janedoe').getByRole('radio', { name: '9:16' }),
  ).toBeChecked();
  await userEvent.click(
    picker('Formato de transmisión de Casa').getByRole('radio', { name: '9:16' }),
  );
  await userEvent.click(
    picker('Formato de transmisión de janedoe').getByRole('radio', { name: '16:9' }),
  );
  expect(argsOf(calls, 'set_vertical_destinations')).toEqual([
    { destinations: ['tw', 'home'] },
    { destinations: ['home'] },
  ]);
});

test.each([
  { state: 'live', current: verticalSetup(), active: true, shown: '9:16' },
  { state: 'without a vertical canvas', current: setup('A'), active: false, shown: '16:9' },
])('the format is locked $state', async ({ current, active, shown }) => {
  const saved: Setup = { ...current, verticalDestinations: ['tw'] };
  const { calls } = fakeBackend({});
  Object.assign(streaming, { active });
  setups.active = saved;
  render(DestinationsPanel, { setup: saved, all: [twitch] });
  const group = screen.getByRole('radiogroup', { name: 'Formato de transmisión de janedoe' });
  for (const option of within(group).getAllByRole('radio')) expect(option).toBeDisabled();
  expect(within(group).getByRole('radio', { name: shown })).toBeChecked();
  await userEvent.click(within(group).getByRole('radio', { name: '16:9' }));
  expect(argsOf(calls, 'set_vertical_destinations')).toEqual([]);
});

test('while live the format shown is the one the link streams, whatever the setup says', () => {
  const saved: Setup = { ...verticalSetup(), verticalDestinations: ['home'] };
  const links = [
    { id: 'tw', vertical: true, state: 'live', bytesSent: 0 },
    { id: 'home', vertical: false, state: 'live', bytesSent: 0 },
  ];
  Object.assign(streaming, { active: true, links });
  render(DestinationsPanel, { setup: saved, all: [twitch, home] });
  const shown = (name: string, format: string) =>
    within(screen.getByRole('radiogroup', { name: `Formato de transmisión de ${name}` })).getByRole(
      'radio',
      { name: format },
    );
  expect(shown('janedoe', '9:16')).toBeChecked();
  expect(shown('Casa', '16:9')).toBeChecked();
});

test('a destination held to 9:16 cannot return in a setup without the vertical format', () => {
  Object.assign(streaming, { active: true, vertical: ['tw'] });
  const { rerender } = render(DestinationsPanel, { setup: setup('A'), all: [twitch, home] });
  expect(screen.getByRole('switch', { name: 'Emitir a janedoe' })).toBeDisabled();
  expect(screen.getByRole('switch', { name: 'Emitir a Casa' })).toBeEnabled();
  expect(
    screen.getByText('Emitía en 9:16 y este setup no tiene formato vertical'),
  ).toBeInTheDocument();
  return rerender({ setup: verticalSetup() }).then(() =>
    expect(screen.getByRole('switch', { name: 'Emitir a janedoe' })).toBeEnabled(),
  );
});
