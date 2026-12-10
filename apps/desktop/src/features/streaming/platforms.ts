import type { Platform } from '$src/shared/bindings/Platform';

/** Platforms with a known ingest, in the order the settings list them. */
export const platforms: readonly Exclude<Platform, 'custom'>[] = ['youtube', 'twitch', 'kick'];

export const platformNames: Record<Platform, string> = {
  twitch: 'Twitch',
  youtube: 'YouTube',
  kick: 'Kick',
  custom: 'RTMP',
};

/** The shortest title every platform accepts: YouTube's. */
export const TITLE_MAX = 100;
