import type { ChatAccount } from '$src/shared/bindings/ChatAccount';
import type { Platform } from '$src/shared/bindings/Platform';

export const openChats = (...platforms: Platform[]): ChatAccount[] =>
  platforms.map((platform) => ({ platform, reach: 'open' }));
