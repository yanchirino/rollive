import { AppEvent } from '$src/shared/bindings/AppEvent';
import {
  isUnreadable,
  unreadableTransitions,
  watchUnreadableTransitions,
} from '$src/features/transition/unreadableTransitions.svelte';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';
import { emitEvent } from '$tests/support/emit';

test('loads the unreadable stingers and follows their changes', async () => {
  let handler = 0;
  fakeBackend({
    [Command.UnreadableTransitions]: () => ['a'],
    [PluginCommand.EventListen]: (args) => {
      handler = Number(args.handler);
      return 1;
    },
  });
  await watchUnreadableTransitions();
  expect(isUnreadable('a')).toBe(true);
  emitEvent(handler, AppEvent['stinger-state'], ['b']);
  expect(unreadableTransitions.ids).toEqual(['b']);
  expect(isUnreadable('a')).toBe(false);
});
