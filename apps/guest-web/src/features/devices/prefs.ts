import type { GuestPrefs } from './GuestPrefs';

const PREFS_KEY = 'rollive.guest.prefs';
const EMPTY: GuestPrefs = { name: '', micId: '', cameraId: '', speakerId: '' };

export const prefs = {
  read(storage: Storage = localStorage): GuestPrefs {
    try {
      const kept = JSON.parse(storage.getItem(PREFS_KEY) ?? '{}') as Partial<GuestPrefs>;
      const text = (value: unknown) => (typeof value === 'string' ? value : '');
      return {
        name: text(kept.name),
        micId: text(kept.micId),
        cameraId: text(kept.cameraId),
        speakerId: text(kept.speakerId),
      };
    } catch {
      return { ...EMPTY };
    }
  },
  save(change: Partial<GuestPrefs>, storage: Storage = localStorage): void {
    storage.setItem(PREFS_KEY, JSON.stringify({ ...prefs.read(storage), ...change }));
  },
};
