import type { Setup } from '$src/shared/bindings/Setup';
import { fakeBackend, type Handlers } from './backend';
import { summary } from './fixtures';

/** The backend the whole app needs to start with `active` as the open setup. */
export function appBackend(active: Setup | null, extra: Handlers = {}) {
  return fakeBackend({
    active_setup: () => active,
    list_setups: () => [summary('Podcast')],
    ...extra,
  });
}
