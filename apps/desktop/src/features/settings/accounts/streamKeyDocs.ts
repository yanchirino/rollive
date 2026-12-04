import type { Platform } from '$src/shared/bindings/Platform';
import type { MessageKey } from '$src/shared/i18n/types';

/** Where each platform shows the stream key, and its official guide. */
export const streamKeyDocs: Record<
  Exclude<Platform, 'custom'>,
  { where: MessageKey; url: string }
> = {
  twitch: { where: 'dest.keyWhere.twitch', url: 'https://dev.twitch.tv/docs/video-broadcast/' },
  youtube: {
    where: 'dest.keyWhere.youtube',
    url: 'https://support.google.com/youtube/answer/2907883',
  },
  kick: {
    where: 'dest.keyWhere.kick',
    url: 'https://help.kick.com/en/articles/7066931-how-to-stream-on-kick-com',
  },
};
