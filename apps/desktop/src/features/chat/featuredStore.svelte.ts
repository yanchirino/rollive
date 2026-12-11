import { listen } from '@tauri-apps/api/event';
import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import type { ChatMessage } from '$src/shared/bindings/ChatMessage';
import type { FeaturedState } from '$src/shared/bindings/FeaturedState';

/** Where a message stands in the featured queue: on screen, or its 1-based place in line. */
export type FeaturedSpot = { onScreen: true } | { onScreen: false; place: number };

export const featured = $state<{ state: FeaturedState }>({
  state: { current: null, waiting: [], remainingMs: null },
});

const same = (a: ChatMessage, b: ChatMessage) => a.platform === b.platform && a.id === b.id;

export function spotOf(message: ChatMessage): FeaturedSpot | null {
  const { current, waiting } = featured.state;
  if (current && same(current, message)) return { onScreen: true };
  const index = waiting.findIndex((m) => same(m, message));
  return index < 0 ? null : { onScreen: false, place: index + 1 };
}

export async function featureMessage(message: ChatMessage): Promise<void> {
  await operate('feature_chat_message', { platform: message.platform, id: message.id });
}

export async function withdrawFeatured(message: ChatMessage): Promise<void> {
  await operate('withdraw_featured', { platform: message.platform, id: message.id });
}

/** Follows the featured queue from the backend; returns the unsubscribe function. */
export async function watchFeatured(): Promise<() => void> {
  const unlisten = await listen<FeaturedState>(
    AppEvent['featured-update'],
    (event) => (featured.state = event.payload),
  );
  featured.state = await operate('featured_status', {});
  return unlisten;
}
