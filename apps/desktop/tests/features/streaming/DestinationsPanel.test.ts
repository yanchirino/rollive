import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { chat } from '$src/features/chat/chatStore.svelte';
import { prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { SettingsSection } from '$src/features/settings/SettingsSection';
import DestinationsPanel from '$src/features/streaming/DestinationsPanel.svelte';
import { accounts } from '$src/features/streaming/accountStore.svelte';
import { broadcast } from '$src/features/streaming/broadcastStore.svelte';
import { streaming, watchStreaming } from '$src/features/streaming/streamingStore.svelte';
import { View } from '$src/features/studio/View';
import { closeView, studio } from '$src/features/studio/studioStore.svelte';
import type { BroadcastInfo } from '$src/shared/bindings/BroadcastInfo';
import type { Destination } from '$src/shared/bindings/Destination';
import type { Setup } from '$src/shared/bindings/Setup';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';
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
    [Command.StreamingStatus]: () => ({ ...IDLE_STREAMING, active: live }),
    [Command.SetStreamedDestinations]: (args) => ({
      ...current,
      destinations: args.destinations,
    }),
    [Command.SetBroadcast]: (args) => ({ ...current, broadcast: args.broadcast }),
    [Command.ConnectAccount]: () => ({ ...DEFAULT_PREFS, destinations: [...all, kick] }),
    [Command.ChatAccounts]: () => ['twitch', 'kick'],
    [Command.SearchCategories]: () => [justChatting],
  });
  prefs.value = { ...DEFAULT_PREFS, destinations: all };
  render(DestinationsPanel, { setup: current, all });
  const sent = (command: Command) => argsOf(backend.calls, command);
  return sent;
}

beforeEach(() => {
  closeView();
  Object.assign(streaming, IDLE_STREAMING);
  chat.accounts = ['twitch'];
  broadcast.failed = [];
  accounts.oauth = ['twitch', 'youtube', 'kick'];
  accounts.failed = null;
});

test('every platform is listed; unconnected ones offer to connect and join the setup', async () => {
  const sent = mount([twitch, home], ['tw']);
  const row = screen.getByText('Kick').closest('li') as HTMLElement;
  await userEvent.click(within(row).getByRole('button', { name: 'Conectar' }));
  await vi.waitFor(() =>
    expect(sent(Command.SetStreamedDestinations).at(-1)).toEqual({ destinations: ['tw', 'kk'] }),
  );
  expect(prefs.value?.destinations.map((d) => d.id)).toEqual(['tw', 'home', 'kk']);
  expect(screen.getAllByRole('switch')).toHaveLength(2);
});

test('toggles pick destinations and the title and category are saved', async () => {
  const sent = mount([twitch, home], ['tw']);
  await userEvent.click(screen.getByRole('switch', { name: 'Emitir a janedoe' }));
  expect(sent(Command.SetStreamedDestinations).at(-1)).toEqual({ destinations: [] });
  const title = screen.getByLabelText('Título de la emisión');
  await userEvent.type(title, 'Ep. 42');
  title.blur();
  expect((sent(Command.SetBroadcast).at(-1)?.broadcast as BroadcastInfo).title).toBe('Ep. 42');
  await userEvent.click(screen.getByRole('button', { name: 'Categoría en Twitch' }));
  await userEvent.type(screen.getByLabelText('Buscar categoría'), 'just');
  await userEvent.click(await screen.findByRole('option', { name: 'Just Chatting' }));
  const saved = sent(Command.SetBroadcast).at(-1)?.broadcast as BroadcastInfo;
  expect(saved.categories).toEqual([justChatting]);
  await userEvent.click(screen.getByRole('button', { name: 'Categoría en Twitch' }));
  await userEvent.click(screen.getByRole('option', { name: 'Sin categoría' }));
  expect((sent(Command.SetBroadcast).at(-1)?.broadcast as BroadcastInfo).categories).toEqual([]);
  await userEvent.click(screen.getByRole('button', { name: 'Destino personalizado' }));
  expect(studio.view).toBe(View.Settings);
  expect(studio.settingsSection).toBe(SettingsSection.Accounts);
});

test('while live: link state, rejected platforms, apply and no WHIP without Opus', async () => {
  const links = [{ id: 'tw', state: 'live', bytesSent: 2048, droppedPackets: 0, attempt: 1 }];
  const sent = mount([twitch, whip], ['tw'], true);
  fakeBackend({
    [Command.StreamingStatus]: () => ({ ...IDLE_STREAMING, active: true, startedAt: 1, links }),
    [Command.ApplyBroadcast]: () => ['twitch'],
  });
  await watchStreaming();
  expect(await screen.findByText('2.0 KB')).toBeInTheDocument();
  expect(screen.getByRole('switch', { name: 'Emitir a Sala' })).toBeDisabled();
  await userEvent.click(screen.getByRole('button', { name: 'Aplicar título y categoría' }));
  await vi.waitFor(() => expect(broadcast.failed).toEqual(['twitch']));
  expect(sent(Command.SetStreamedDestinations)).toEqual([]);
});

test('without sign-in for the platform, connect opens its stream key editor', async () => {
  accounts.oauth = [];
  const sent = mount([twitch], ['tw']);
  const row = screen.getByText('Kick').closest('li') as HTMLElement;
  await userEvent.click(within(row).getByRole('button', { name: 'Conectar' }));
  expect(sent(Command.ConnectAccount)).toEqual([]);
  expect(studio.view).toBe(View.Settings);
  expect(studio.settingsSection).toBe(SettingsSection.Accounts);
  expect(studio.settingsPlatform).toBe('kick');
});

test('a failed sign-in says so on its row', async () => {
  mount([twitch], ['tw']);
  fakeBackend({
    [Command.ConnectAccount]: () => {
      throw new Error('denied');
    },
  });
  const row = screen.getByText('Kick').closest('li') as HTMLElement;
  await userEvent.click(within(row).getByRole('button', { name: 'Conectar' }));
  expect(await within(row).findByText('No se pudo conectar')).toBeInTheDocument();
});

test('YouTube broadcasts start private and the visibility is saved', async () => {
  chat.accounts = ['youtube'];
  const youtube = destination({ id: 'yt', platform: 'youtube', name: 'janedoe' });
  const sent = mount([youtube], ['yt']);
  const privacy = screen.getByLabelText('Visibilidad');
  expect(privacy).toHaveValue('private');
  await userEvent.selectOptions(privacy, 'unlisted');
  expect((sent(Command.SetBroadcast).at(-1)?.broadcast as BroadcastInfo).privacy).toBe('unlisted');
});

test('with a stream key only, the YouTube visibility shows but waits for an account', () => {
  const youtube = destination({ id: 'yt', platform: 'youtube', name: 'janedoe' });
  mount([youtube], ['yt']);
  expect(screen.getByLabelText('Visibilidad')).toBeDisabled();
});
