import type { ServerMessage } from '$src/bindings/ServerMessage';

/** A record, so a message type added on the server fails to compile until listed here. */
const TYPES: Record<ServerMessage['type'], true> = {
  waiting: true,
  admitted: true,
  removed: true,
  answer: true,
  refused: true,
  chat: true,
  onAir: true,
};

function isServerMessage(value: unknown): value is ServerMessage {
  if (typeof value !== 'object' || value === null || !('type' in value)) return false;
  return typeof value.type === 'string' && Object.hasOwn(TYPES, value.type);
}

/** The message carried by a signaling frame, or `null` for anything unexpected. */
export function parseServerMessage(text: string): ServerMessage | null {
  try {
    const value: unknown = JSON.parse(text);
    return isServerMessage(value) ? value : null;
  } catch {
    return null;
  }
}
