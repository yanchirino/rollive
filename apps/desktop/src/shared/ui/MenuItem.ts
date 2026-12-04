import type { LucideIcon } from '@lucide/svelte';

export interface MenuItem {
  label: string;
  onselect?: () => void;
  /** Opens as a submenu instead of running an action. */
  children?: readonly MenuItem[];
  danger?: boolean;
  disabled?: boolean;
  checked?: boolean;
  /** Starts a new block of the menu, under this heading if given. */
  separated?: boolean;
  heading?: string;
  /** Marks where the item comes from, shown after its label. */
  icon?: LucideIcon;
}
