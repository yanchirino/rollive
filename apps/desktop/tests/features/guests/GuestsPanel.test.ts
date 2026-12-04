import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import GuestsPanel from '$src/features/guests/GuestsPanel.svelte';
import { guests, openGuests, syncGuestServer } from '$src/features/guests/guestsStore.svelte';
import { guestSlots } from '$src/features/guests/guestSlots';
import { SettingsSection } from '$src/features/settings/SettingsSection';
import { View } from '$src/features/studio/View';
import { closeView, studio } from '$src/features/studio/studioStore.svelte';
import StudioShell from '$src/features/studio/StudioShell.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import type { Guest } from '$src/shared/bindings/Guest';
import type { GuestSettings } from '$src/shared/bindings/GuestSettings';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { guestSettings } from '$tests/support/fixtures';

const guest = (name: string, slot: number | null): Guest => ({
  id: name,
  name,
  agent: 'Chrome · macOS',
  audioOnly: false,
  state: slot === null ? 'waiting' : 'admitted',
  slot,
});

function room(list: Guest[]) {
  guests.room = { settings: guestSettings().room, guests: list };
}

beforeEach(() => {
  closeView();
  guests.invite = null;
  room([]);
});

test('the link says whether it reaches the Internet or only the local network', async () => {
  render(GuestsPanel, { settings: guestSettings(true) });
  expect(screen.getByText('Preparando enlace…')).toBeInTheDocument();
  expect(screen.getByText('Sin invitados')).toBeInTheDocument();
  guests.invite = { url: 'http://192.168.1.4:8080', tunneled: false };
  expect(await screen.findByText('Solo en tu red local')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Configurar Cloudflare' }));
  expect(studio.view).toBe(View.Settings);
  expect(studio.settingsSection).toBe(SettingsSection.Advanced);
  guests.invite = { url: 'https://estudio.example.com', tunneled: true };
  expect(await screen.findByText('Internet')).toBeInTheDocument();
  expect(screen.queryByText('Configurar Cloudflare')).not.toBeInTheDocument();
});

test('room and slot options are saved in the setup', async () => {
  const saved: GuestSettings[] = [];
  const current = richSetup();
  fakeBackend({
    [Command.SetGuestSettings]: (args) => {
      saved.push(args.settings as GuestSettings);
      return current;
    },
  });
  room([guest('Leo', 2)]);
  render(GuestsPanel, { settings: guestSettings(true) });
  await userEvent.click(screen.getByRole('switch', { name: 'Permitir solo audio' }));
  expect(saved.at(-1)?.room.allowAudioOnly).toBe(true);
  const card = within(screen.getByRole('group', { name: 'Leo' }));
  await userEvent.click(card.getByRole('switch', { name: 'No oye su propia voz' }));
  expect(saved.at(-1)?.slots[1].mixMinus).toBe(false);
  expect(saved.at(-1)?.slots[0].mixMinus).toBe(true);
});

test('waiting guests are admitted or rejected', async () => {
  const { calls } = fakeBackend({
    [Command.AdmitGuest]: () => null,
    [Command.RemoveGuest]: () => null,
  });
  room([guest('Marta', null), guest('Leo', 1)]);
  render(GuestsPanel, { settings: guestSettings(true) });
  await userEvent.click(screen.getByRole('button', { name: 'Admitir' }));
  await userEvent.click(screen.getByRole('button', { name: 'Rechazar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Quitar' }));
  expect(calls.map((c) => [c.command, c.args.id])).toEqual([
    [Command.AdmitGuest, 'Marta'],
    [Command.RemoveGuest, 'Marta'],
    [Command.RemoveGuest, 'Leo'],
  ]);
  expect(screen.getByText('1 de 6')).toBeInTheDocument();
});

test('slots list who fills them', () => {
  room([guest('Leo', 1)]);
  expect(guestSlots().map((s) => s.label)).toEqual([
    'Invitado 1 · Leo',
    'Invitado 2 · libre',
    'Invitado 3 · libre',
    'Invitado 4 · libre',
    'Invitado 5 · libre',
    'Invitado 6 · libre',
  ]);
});

test('the room runs and the tab shows only while the setup has guests', async () => {
  const current = { ...richSetup(), guests: guestSettings(true) };
  setups.active = current;
  const { calls } = fakeBackend({
    [Command.GuestRoom]: () => guests.room,
    [Command.OpenGuests]: () => ({ url: 'http://192.168.1.4:8080', tunneled: false }),
  });
  const stop = syncGuestServer();
  const shell = render(StudioShell, { setup: current, onaddsource: vi.fn() });
  const side = () => within(screen.getByRole('navigation', { name: 'Panel lateral' }));
  await userEvent.click(side().getByRole('button', { name: /Invitados/ }));
  expect(await screen.findByText('Solo en tu red local')).toBeInTheDocument();
  expect(screen.getByLabelText('Escribe un mensaje…')).toBeInTheDocument();
  expect(calls.some((c) => c.command === Command.OpenGuests)).toBe(true);
  shell.unmount();
  setups.active = richSetup();
  render(StudioShell, { setup: setups.active, onaddsource: vi.fn() });
  expect(side().queryByRole('button', { name: /Invitados/ })).not.toBeInTheDocument();
  await vi.waitFor(() => expect(guests.invite).toBeNull());
  expect(calls.some((c) => c.command === Command.CloseGuests)).toBe(true);
  stop();
});

test('a room that fails to open says so and can be retried', async () => {
  let fail = true;
  guests.invite = null;
  fakeBackend({
    [Command.GuestRoom]: () => guests.room,
    [Command.OpenGuests]: () => {
      if (fail) throw new Error('no server');
      return { url: 'https://sala.trycloudflare.com', tunneled: true };
    },
  });
  await openGuests();
  render(GuestsPanel, { settings: guestSettings(true) });
  expect(screen.getByText('No se pudo preparar el enlace')).toBeInTheDocument();
  fail = false;
  await userEvent.click(screen.getByRole('button', { name: 'Reintentar' }));
  expect(await screen.findByText('https://sala.trycloudflare.com')).toBeInTheDocument();
});

test('copying the link confirms it on the button', async () => {
  const user = userEvent.setup();
  render(GuestsPanel, { settings: guestSettings(true) });
  guests.invite = { url: 'https://estudio.example.com', tunneled: true };
  await user.click(await screen.findByRole('button', { name: 'Copiar' }));
  expect(await navigator.clipboard.readText()).toBe('https://estudio.example.com');
  expect(await screen.findByRole('button', { name: 'Copiado' })).toBeInTheDocument();
});

test('an admitted guest can be added to the edited scene once', async () => {
  const current = richSetup();
  const backend = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  setups.active = current;
  room([guest('Yan', 1)]);
  render(GuestsPanel, { settings: guestSettings(true) });
  await userEvent.click(screen.getByRole('button', { name: 'Añadir a la escena' }));
  expect(sceneCommands(backend.calls)).toEqual([
    {
      op: 'addSource',
      scene: 's1',
      name: 'Yan',
      kind: { type: 'remoteGuest', slot: 1, followsGuest: true },
    },
  ]);
  const scene = current.scenes.scenes[0];
  setups.active = {
    ...current,
    scenes: {
      ...current.scenes,
      sources: [
        ...current.scenes.sources,
        {
          ...current.scenes.sources[0],
          id: 'g1',
          kind: { type: 'remoteGuest', slot: 1, followsGuest: true },
        },
      ],
      scenes: scene
        ? [{ ...scene, items: [...scene.items, { ...scene.items[0], id: 'gi', source: 'g1' }] }]
        : [],
    },
  } as typeof current;
  await vi.waitFor(() =>
    expect(screen.queryByRole('button', { name: 'Añadir a la escena' })).not.toBeInTheDocument(),
  );
});
