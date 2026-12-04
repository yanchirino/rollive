import type { HotkeyRow } from './HotkeyRow';

export interface HotkeySection {
  key: string;
  heading: string;
  rows: HotkeyRow[];
}
