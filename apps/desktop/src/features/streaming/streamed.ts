import type { Destination } from '$src/shared/bindings/Destination';
import type { Setup } from '$src/shared/bindings/Setup';

/** The shared destinations the setup streams to. */
export function streamed(setup: Setup, all: readonly Destination[]): Destination[] {
  return all.filter((d) => setup.destinations.includes(d.id));
}
