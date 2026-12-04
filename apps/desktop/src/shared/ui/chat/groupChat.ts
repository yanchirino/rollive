import type { ChatEntry } from './ChatEntry';
import { type ChatRow, ChatRowKind } from './ChatRow';
import { GROUP_GAP_MS } from './GROUP_GAP_MS';
import { startOfDay } from './startOfDay';

/** Day dividers and author groups, as messaging apps lay a conversation out. */
export function groupChat(entries: ChatEntry[]): ChatRow[] {
  const rows: ChatRow[] = [];
  let previous: ChatEntry | null = null;
  for (const entry of entries) {
    const day = startOfDay(entry.at);
    const newDay = previous === null || startOfDay(previous.at) !== day;
    if (newDay) rows.push({ kind: ChatRowKind.Day, day });
    const first =
      newDay ||
      previous === null ||
      previous.mine !== entry.mine ||
      previous.author !== entry.author ||
      entry.at - previous.at > GROUP_GAP_MS;
    rows.push({ kind: ChatRowKind.Message, entry, first });
    previous = entry;
  }
  return rows;
}
