import type { ChatEntry } from './ChatEntry';

export const ChatRowKind = {
  Day: 'day',
  Message: 'message',
} as const;

export type ChatRow =
  | { kind: typeof ChatRowKind.Day; day: number }
  | { kind: typeof ChatRowKind.Message; entry: ChatEntry; first: boolean };
