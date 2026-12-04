import type { LucideIcon } from '@lucide/svelte';

export interface Tab<T> {
  id: T;
  label: string;
  icon: LucideIcon;
}
