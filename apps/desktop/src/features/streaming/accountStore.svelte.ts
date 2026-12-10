import { operate } from '$src/shared/ipc/operate';
import type { AppPrefs } from '$src/shared/bindings/AppPrefs';
import type { Destination } from '$src/shared/bindings/Destination';
import type { Platform } from '$src/shared/bindings/Platform';
import { prefs } from '../settings/prefs/prefsStore.svelte';

/** Platforms this build signs in to, and the one whose last sign-in failed. */
export const accounts = $state<{ oauth: Platform[]; failed: Platform | null }>({
  oauth: [],
  failed: null,
});

export async function loadOAuthPlatforms(): Promise<void> {
  accounts.oauth = await operate('oauth_platforms', {});
}

function adopt(next: AppPrefs): Destination[] {
  if (prefs.value) prefs.value = { ...prefs.value, destinations: next.destinations };
  return next.destinations;
}

/** Signs in with the platform; resolves to its shared destination, or nothing if it failed. */
export async function connectAccount(platform: Platform): Promise<Destination | undefined> {
  accounts.failed = null;
  try {
    const all = adopt(await operate('connect_account', { platform }));
    return all.find((d) => d.platform === platform);
  } catch {
    accounts.failed = platform;
    return undefined;
  }
}

export async function disconnectAccount(platform: Platform): Promise<void> {
  adopt(await operate('disconnect_account', { platform }));
}
