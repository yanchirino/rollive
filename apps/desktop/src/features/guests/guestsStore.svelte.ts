import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import type { GuestSettings } from '$src/shared/bindings/GuestSettings';
import type { Room } from '$src/shared/bindings/Room';
import { supportsGuests } from '../setups/setupKinds';
import { setups } from '../setups/setupStore.svelte';
import type { Invite } from '$src/shared/bindings/Invite';

interface GuestsState {
  room: Room;
  invite: Invite | null;
  failed: boolean;
}

export const guests = $state<GuestsState>({
  room: { settings: { waitingRoom: true, allowAudioOnly: false }, guests: [] },
  invite: null,
  failed: false,
});

export const admitted = () =>
  guests.room.guests
    .filter((g) => g.state === 'admitted')
    .sort((a, b) => (a.slot ?? 0) - (b.slot ?? 0));
export const waiting = () => guests.room.guests.filter((g) => g.state === 'waiting');
export const inSlot = (slot: number) => admitted().find((g) => g.slot === slot);

/** Starts the server and tunnel; the invitation link arrives once the tunnel is up. */
export async function openGuests(): Promise<void> {
  guests.failed = false;
  try {
    guests.room = await operate('guest_room', {});
    guests.invite = await operate('open_guests', {});
  } catch {
    guests.failed = true;
  }
}

export async function closeGuests(): Promise<void> {
  await operate('close_guests', {});
  guests.room = { ...guests.room, guests: [] };
  guests.invite = null;
}

export async function admitGuest(id: string): Promise<void> {
  await operate('admit_guest', { id });
}

export async function removeGuest(id: string): Promise<void> {
  await operate('remove_guest', { id });
}

export async function setGuestSettings(settings: GuestSettings): Promise<void> {
  setups.active = await operate('set_guest_settings', { settings });
}

/** Runs the guest server exactly while the active setup takes guests; returns the stop function. */
export function syncGuestServer(): () => void {
  let running = false;
  return $effect.root(() => {
    $effect(() => {
      const setup = setups.active;
      const wanted = !!setup && setup.guests.enabled && supportsGuests(setup.kind);
      if (wanted === running) return;
      running = wanted;
      void (wanted ? openGuests() : closeGuests());
    });
  });
}

/** Follows room changes from the backend; returns the unsubscribe function. */
export function watchGuests(): Promise<() => void> {
  return listen<Room>(AppEvent['guests-room'], (event) => (guests.room = event.payload));
}
