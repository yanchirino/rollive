import type { Setup } from '$src/shared/bindings/Setup';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend, type Handlers } from './backend';
import { summary } from './fixtures';

/** The backend the whole app needs to start with `active` as the open setup. */
export function appBackend(active: Setup | null, extra: Handlers = {}) {
  return fakeBackend({
    [Command.ActiveSetup]: () => active,
    [Command.ListSetups]: () => [summary('Podcast')],
    ...extra,
  });
}
