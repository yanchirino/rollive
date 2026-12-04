import { Bookmark, Film, LayoutDashboard, SlidersHorizontal } from '@lucide/svelte';
import type { LucideIcon } from '@lucide/svelte';
import type { MessageKey } from '$src/shared/i18n/types';
import { View } from './View';

export interface RailItem {
  view: View;
  icon: LucideIcon;
  label: MessageKey;
}

export const railItems: readonly RailItem[] = [
  { view: View.Studio, icon: LayoutDashboard, label: 'rail.studio' },
  { view: View.Recordings, icon: Film, label: 'rail.recordings' },
  { view: View.Setups, icon: Bookmark, label: 'rail.setups' },
];

export const settingsItem: RailItem = {
  view: View.Settings,
  icon: SlidersHorizontal,
  label: 'rail.settings',
};
