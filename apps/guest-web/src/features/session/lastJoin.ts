const JOIN_KEY = 'rollive.guest.join';

export interface JoinDetails {
  name: string;
  audioOnly: boolean;
}

/** What this tab joined with, so a reload enters again on its own; cleared on leaving. */
export const lastJoin = {
  read(storage: Storage = sessionStorage): JoinDetails | null {
    const kept = storage.getItem(JOIN_KEY);
    if (!kept) return null;
    const parsed = JSON.parse(kept) as Partial<JoinDetails>;
    return typeof parsed.name === 'string' && typeof parsed.audioOnly === 'boolean'
      ? { name: parsed.name, audioOnly: parsed.audioOnly }
      : null;
  },
  save(details: JoinDetails, storage: Storage = sessionStorage): void {
    storage.setItem(JOIN_KEY, JSON.stringify(details));
  },
  clear(storage: Storage = sessionStorage): void {
    storage.removeItem(JOIN_KEY);
  },
};
