import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import type { ChatAccount } from '$src/shared/bindings/ChatAccount';
import type { ChatDelivery } from '$src/shared/bindings/ChatDelivery';
import type { ChatMessage } from '$src/shared/bindings/ChatMessage';
import type { ChatUpdate } from '$src/shared/bindings/ChatUpdate';
import type { Platform } from '$src/shared/bindings/Platform';

/** Oldest messages are dropped past this many, so a long stream never grows memory. */
export const CHAT_LIMIT = 500;
/** How long after sending a platform's copy of our message is taken as its echo. */
export const ECHO_WINDOW_MS = 30_000;

export type DeliveryState = 'sending' | 'confirmed' | 'failed';

export interface Delivery {
  platform: Platform;
  state: DeliveryState;
  error: string | null;
  /** The platform already sent our message back, so later copies are someone else's. */
  echoed: boolean;
}

/** A message sent from here, shown once for every platform it went to. */
export interface OwnLine {
  own: true;
  id: string;
  text: string;
  sentAt: number;
  deliveries: Delivery[];
}

export type ChatLine = ChatMessage | OwnLine;

interface ChatState {
  messages: ChatLine[];
  accounts: ChatAccount[];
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

export const isOwnLine = (line: ChatLine): line is OwnLine => 'own' in line;

/** Written by the channel owner, which is the account Rollive sends with. */
export const isOwnMessage = (message: ChatMessage) =>
  message.badges.some((b) => b.role === 'owner');

const same = (a: ChatLine, b: { platform: Platform; id: string }) =>
  !isOwnLine(a) && a.platform === b.platform && a.id === b.id;

const normalized = (text: string) => text.trim().replace(/\s+/g, ' ');

export const textOf = (message: ChatMessage) =>
  message.parts.map((p) => (p.type === 'text' ? p.text : p.name)).join('');

let sent = 0;

/** Marks our pending line as echoed on `message.platform`; false when it is not our echo. */
function absorbEcho(message: ChatMessage): boolean {
  const text = normalized(textOf(message));
  const now = Date.now();
  const line = chat.messages.find(
    (l): l is OwnLine =>
      isOwnLine(l) &&
      now - l.sentAt < ECHO_WINDOW_MS &&
      normalized(l.text) === text &&
      l.deliveries.some((d) => d.platform === message.platform && !d.echoed),
  );
  if (!line) return false;
  updateDeliveries(line.id, (d) =>
    d.platform === message.platform && d.state !== 'failed'
      ? { ...d, state: 'confirmed', echoed: true }
      : d,
  );
  return true;
}

function updateDeliveries(id: string, change: (delivery: Delivery) => Delivery) {
  chat.messages = chat.messages.map((l) =>
    isOwnLine(l) && l.id === id ? { ...l, deliveries: l.deliveries.map(change) } : l,
  );
}

export function applyUpdate(update: ChatUpdate): void {
  if (update.type === 'message') {
    const message: ChatMessage = {
      id: update.id,
      platform: update.platform,
      author: update.author,
      authorId: update.authorId,
      parts: update.parts,
      color: update.color,
      badges: update.badges,
      amount: update.amount,
      kind: update.kind,
    };
    if (absorbEcho(message)) return;
    // Gift combos and closed polls reuse the id of the line they update.
    chat.messages = chat.messages.some((m) => same(m, message))
      ? chat.messages.map((m) => (same(m, message) ? message : m))
      : [...chat.messages, message].slice(-CHAT_LIMIT);
  } else if (update.type === 'deleted') {
    chat.messages = chat.messages.filter((m) => !same(m, update));
  } else if (update.type === 'cleared') {
    chat.messages = chat.messages.filter(
      (m) => isOwnLine(m) || !(m.platform === update.platform && m.author === update.author),
    );
  } else if (update.type === 'membersOnly') {
    const others = chat.membersOnly.filter((p) => p !== update.platform);
    chat.membersOnly = update.on ? [...others, update.platform] : others;
  } else {
    chat.accounts = chat.accounts.map((a) =>
      a.platform === update.platform ? { ...a, reach: update.reach } : a,
    );
  }
}

export const accountOf = (platform: Platform) => chat.accounts.find((a) => a.platform === platform);

export async function loadAccounts(): Promise<void> {
  chat.accounts = await operate('chat_accounts', {});
}

export async function sendChat(text: string, platforms: Platform[]): Promise<void> {
  sent += 1;
  const id = `own-${sent}`;
  const line: OwnLine = {
    own: true,
    id,
    text,
    sentAt: Date.now(),
    deliveries: platforms.map((platform) => ({
      platform,
      state: 'sending',
      error: null,
      echoed: false,
    })),
  };
  chat.messages = [...chat.messages, line].slice(-CHAT_LIMIT);
  let results: ChatDelivery[];
  try {
    results = await operate('send_chat', { text, platforms });
  } catch (error) {
    results = platforms.map((platform) => ({ platform, error: String(error) }));
  }
  updateDeliveries(id, (d) => {
    const result = results.find((r) => r.platform === d.platform);
    if (result?.error) return { ...d, state: 'failed', error: result.error };
    return { ...d, state: 'confirmed' };
  });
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
  const unlisten = await listen<ChatUpdate>(AppEvent['chat-update'], (event) =>
    applyUpdate(event.payload),
  );
  chat.messages = await operate('chat_history', {});
  return unlisten;
}
