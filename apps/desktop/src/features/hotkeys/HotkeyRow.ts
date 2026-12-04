import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';

export interface HotkeyRow {
  target: HotkeyTarget;
  label: string;
  /** The label with its owner, for search and for naming it in a conflict. */
  fullLabel: string;
}
