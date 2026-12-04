import {
  Eye,
  Film,
  Headphones,
  Keyboard,
  Link2,
  Monitor,
  SlidersHorizontal,
  SquareTerminal,
} from '@lucide/svelte';
import type { LucideIcon } from '@lucide/svelte';
import type { MessageKey } from '$src/shared/i18n/types';
import { SettingsSection } from './SettingsSection';

export interface SettingsNavItem {
  section: SettingsSection;
  icon: LucideIcon;
  label: MessageKey;
}

export const settingsSections: readonly SettingsNavItem[] = [
  { section: SettingsSection.General, icon: SlidersHorizontal, label: 'settings.general' },
  { section: SettingsSection.Output, icon: Film, label: 'settings.output' },
  { section: SettingsSection.Audio, icon: Headphones, label: 'settings.audio' },
  { section: SettingsSection.Video, icon: Monitor, label: 'settings.video' },
  { section: SettingsSection.Hotkeys, icon: Keyboard, label: 'settings.hotkeys' },
  { section: SettingsSection.Accounts, icon: Link2, label: 'settings.accounts' },
  { section: SettingsSection.Accessibility, icon: Eye, label: 'settings.accessibility' },
  { section: SettingsSection.Advanced, icon: SquareTerminal, label: 'settings.advanced' },
];
