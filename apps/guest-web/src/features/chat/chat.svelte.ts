import type { ChatEntry } from '$ui/chat/ChatEntry';

interface ChatState {
  entries: ChatEntry[];
  open: boolean;
  unread: boolean;
}

export const chat = $state<ChatState>({ entries: [], open: false, unread: false });

export function addChat(author: string | null, text: string, mine: boolean): void {
  chat.entries.push({ author, text, mine, at: Date.now() });
  if (!mine && !chat.open) chat.unread = true;
}

export function toggleChat(): void {
  chat.open = !chat.open;
  if (chat.open) chat.unread = false;
}
