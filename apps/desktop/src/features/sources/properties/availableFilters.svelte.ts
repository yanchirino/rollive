import { operate } from '$src/shared/ipc/operate';
import { SvelteSet } from 'svelte/reactivity';
import type { FilterType } from '$src/shared/bindings/FilterType';

/** Filter types this machine can run; hardware-bound ones stay out until supported. */
export const availableFilters = new SvelteSet<FilterType>();

export async function loadAvailableFilters(): Promise<void> {
  availableFilters.clear();
  for (const type of await operate('available_filters', {})) availableFilters.add(type);
}
