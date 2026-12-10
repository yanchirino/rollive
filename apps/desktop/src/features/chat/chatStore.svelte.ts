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
  /** Platforms whose chat only members can write in. */
  membersOnly: Platform[];
  /** Authors banned from Rollive in this session, so the ban can be lifted. */
  banned: BannedAuthor[];
}

export interface BannedAuthor {
  platform: Platform;
  authorId: string;
  author: string;
}

export const chat = $state<ChatState>({
  messages: [],
  accounts: [],
  membersOnly: [],
  banned: [],
});

const same = (a: ChatMessage, b: { platform: Platform; id: string }) =>
  a.platform === b.platform && a.id === b.id;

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
    // Gift combos and closed polls reuse the id of the line they update.
    chat.messages = chat.messages.some((m) => same(m, message))
      ? chat.messages.map((m) => (same(m, message) ? message : m))
      : [...chat.messages, message].slice(-CHAT_LIMIT);
  } else if (update.type === 'deleted') {
    chat.messages = chat.messages.filter((m) => !same(m, update));
  } else if (update.type === 'cleared') {
    chat.messages = chat.messages.filter(
      (m) => !(m.platform === update.platform && m.author === update.author),
    );
  } else {
    const others = chat.membersOnly.filter((p) => p !== update.platform);
    chat.membersOnly = update.on ? [...others, update.platform] : others;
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

export async function banAuthor(target: BannedAuthor): Promise<void> {
  const { platform, authorId } = target;
  await operate('ban_chat_user', { platform, authorId });
  chat.messages = chat.messages.filter(
    (m) => !(m.platform === platform && m.authorId === authorId),
  );
  chat.banned = [...chat.banned, target];
}

export async function unbanAuthor(target: BannedAuthor): Promise<void> {
  const { platform, authorId } = target;
  await operate('unban_chat_user', { platform, authorId });
  chat.banned = chat.banned.filter((b) => b !== target);
}

/** Follows chat updates from the backend; returns the unsubscribe function. */
export async function watchChat(): Promise<() => void> {
  await loadAccounts();
  return listen<ChatUpdate>(AppEvent['chat-update'], (event) => applyUpdate(event.payload));
}
