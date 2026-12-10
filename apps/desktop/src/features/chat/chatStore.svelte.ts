import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import type { ChatMessage } from '$src/shared/bindings/ChatMessage';
import type { ChatUpdate } from '$src/shared/bindings/ChatUpdate';
import type { Platform } from '$src/shared/bindings/Platform';

/** Oldest messages are dropped past this many, so a long stream never grows memory. */
export const CHAT_LIMIT = 500;

interface ChatState {
  messages: ChatMessage[];
  accounts: Platform[];
}

export const chat = $state<ChatState>({ messages: [], accounts: [] });

export function applyUpdate(update: ChatUpdate): void {
  if (update.type === 'message') {
    const message: ChatMessage = {
      id: update.id,
      platform: update.platform,
      author: update.author,
      authorId: update.authorId,
      text: update.text,
      kind: update.kind,
    };
    chat.messages = [...chat.messages, message].slice(-CHAT_LIMIT);
  } else if (update.type === 'deleted') {
    chat.messages = chat.messages.filter(
      (m) => !(m.platform === update.platform && m.id === update.id),
    );
  } else {
    chat.messages = chat.messages.filter(
      (m) => !(m.platform === update.platform && m.author === update.author),
    );
  }
}

export async function loadAccounts(): Promise<void> {
  chat.accounts = await operate('chat_accounts', {});
}

export async function sendChat(text: string, platforms: Platform[]): Promise<void> {
  await operate('send_chat', { text, platforms });
}

export async function deleteMessage(platform: Platform, id: string): Promise<void> {
  await operate('delete_chat_message', { platform, id });
}

export async function timeoutAuthor(platform: Platform, authorId: string): Promise<void> {
  await operate('timeout_chat_user', { platform, authorId });
}

/** Follows chat updates from the backend; returns the unsubscribe function. */
export async function watchChat(): Promise<() => void> {
  await loadAccounts();
  return listen<ChatUpdate>(AppEvent['chat-update'], (event) => applyUpdate(event.payload));
}
