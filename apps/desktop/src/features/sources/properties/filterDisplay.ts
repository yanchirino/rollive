import { Puzzle } from '@lucide/svelte';
import type { LucideIcon } from '@lucide/svelte';
import type { FilterKind } from '$src/shared/bindings/FilterKind';
import { t } from '$src/shared/i18n/translator.svelte';
import { findExtension } from '../../extensions/extensionsStore.svelte';
import { filterTypes } from './filterTypes';

/** The name and icon a filter is listed with; extension filters use their manifest name. */
export function filterDisplay(kind: FilterKind): { name: string; icon: LucideIcon } {
  if (kind.type === 'extension') {
    return { name: findExtension(kind.extension)?.name ?? kind.extension, icon: Puzzle };
  }
  const info = filterTypes[kind.type];
  return { name: t(info.label), icon: info.icon };
}
