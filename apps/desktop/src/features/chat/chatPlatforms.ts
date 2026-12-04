import type { Destination } from '$src/shared/bindings/Destination';
import type { Platform } from '$src/shared/bindings/Platform';

/** Platforms whose chat is followed: YouTube via the account, Twitch and Kick via a channel. */
export function chatPlatforms(streamed: readonly Destination[]): Platform[] {
  const followed = streamed.filter(
    (d) => d.platform === 'youtube' || (d.platform !== 'custom' && d.channel),
  );
  return [...new Set(followed.map((d) => d.platform))];
}
