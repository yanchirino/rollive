import { SvelteSet } from 'svelte/reactivity';
import type { FilterType } from '$src/shared/bindings/FilterType';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

/** Filter types this machine can run; hardware-bound ones stay out until supported. */
export const availableFilters = new SvelteSet<FilterType>();

export async function loadAvailableFilters(): Promise<void> {
  availableFilters.clear();
  for (const type of await call(Command.AvailableFilters, {})) availableFilters.add(type);
}
