import type { Platform } from '$src/shared/bindings/Platform';

/** Longest message each platform's chat accepts. */
export const CHAT_LENGTH: Record<Platform, number> = {
  youtube: 200,
  twitch: 500,
  kick: 500,
  custom: 500,
};

/** The text must fit every platform it goes to. */
export const lengthLimit = (platforms: readonly Platform[]) =>
  Math.min(...platforms.map((p) => CHAT_LENGTH[p]));
