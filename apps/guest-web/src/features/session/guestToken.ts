const TOKEN_KEY = 'rollive.guest.token';

/** This browser's id for the studio, kept so a reload or a cut gets the same slot back. */
export function guestToken(storage: Storage = localStorage): string {
  const kept = storage.getItem(TOKEN_KEY);
  if (kept) return kept;
  const token = crypto.randomUUID();
  storage.setItem(TOKEN_KEY, token);
  return token;
}
