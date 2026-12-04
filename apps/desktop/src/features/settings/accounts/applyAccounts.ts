import type { Destination } from '$src/shared/bindings/Destination';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import type { AccountsDraft } from './AccountsDraft';

const NO_KEY = '';

/** Stores typed keys and forgets the keys of removed destinations. */
export async function applyAccounts(saved: Destination[], draft: AccountsDraft): Promise<void> {
  const kept = new Set(draft.destinations.map((d) => d.id));
  const removed = saved.filter((d) => !kept.has(d.id)).map((d) => d.id);
  for (const id of removed) await call(Command.SetStreamKey, { id, key: NO_KEY });
  for (const [id, key] of Object.entries(draft.keys)) {
    if (kept.has(id)) await call(Command.SetStreamKey, { id, key });
  }
}
