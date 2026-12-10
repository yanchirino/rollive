import { operate } from '$src/shared/ipc/operate';
import type { Destination } from '$src/shared/bindings/Destination';
import type { AccountsDraft } from './AccountsDraft';

const NO_KEY = '';

/** Stores typed keys and forgets the keys of removed destinations. */
export async function applyAccounts(saved: Destination[], draft: AccountsDraft): Promise<void> {
  const kept = new Set(draft.destinations.map((d) => d.id));
  const removed = saved.filter((d) => !kept.has(d.id)).map((d) => d.id);
  for (const id of removed) await operate('set_stream_key', { id, key: NO_KEY });
  for (const [id, key] of Object.entries(draft.keys)) {
    if (kept.has(id)) await operate('set_stream_key', { id, key });
  }
}
