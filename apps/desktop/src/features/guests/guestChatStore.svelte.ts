import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import type { ChatLine } from '$src/shared/bindings/ChatLine';
import type { ChatEntry } from '$src/shared/ui/chat/ChatEntry';

export const guestChat = $state<{ entries: ChatEntry[] }>({ entries: [] });

export async function sendGuestChat(text: string): Promise<void> {
  const trimmed = text.trim();
  if (!trimmed) return;
  await operate('send_guest_chat', { text: trimmed });
  guestChat.entries.push({ author: null, text: trimmed, mine: true, at: Date.now() });
}

export function receiveGuestChat(line: ChatLine): void {
  guestChat.entries.push({ ...line, mine: false, at: Date.now() });
}

export function watchGuestChat(): Promise<() => void> {
  return listen<ChatLine>(AppEvent['guest-chat'], (event) => receiveGuestChat(event.payload));
}
