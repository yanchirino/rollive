import { appHotkey, bindGlobalHotkeys, globalCombos } from '$src/features/hotkeys/bindHotkeys';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import { Command } from '$src/shared/ipc/Command';
import { keydown as key } from '$tests/features/hotkeys/keydown';
import {
  hotkeys,
  intro,
  muteMusic,
  start,
  stop,
  transition,
} from '$tests/features/hotkeys/sampleHotkeys';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend } from '$tests/support/backend';

test('only combinations nobody types into listen globally', () => {
  expect(globalCombos(hotkeys)).toEqual(['F1', 'CmdOrCtrl+Shift+R']);
});

test('app combinations skip fields and the ones that listen globally', () => {
  const run = vi.fn();
  expect(appHotkey(key({ key: ' ', code: 'Space' }), hotkeys, run)).toBe(true);
  expect(run).toHaveBeenLastCalledWith([transition]);
  expect(appHotkey(key({ key: '1', code: 'Digit1', metaKey: true }), hotkeys, run)).toBe(true);
  expect(run).toHaveBeenLastCalledWith([intro]);
  expect(appHotkey(key({ key: 'F1', code: 'F1' }), hotkeys, run)).toBe(false);
  expect(appHotkey(key({ key: 'x', code: 'KeyX' }), hotkeys, run)).toBe(false);
  expect(appHotkey(key({ key: 'Alt', code: 'AltLeft' }), hotkeys, run)).toBe(false);
  const field = document.createElement('input');
  const typed = key({ key: ' ', code: 'Space' });
  Object.defineProperty(typed, 'target', { value: field });
  expect(appHotkey(typed, hotkeys, run)).toBe(false);
  const handled = key({ key: ' ', code: 'Space', cancelable: true });
  handled.preventDefault();
  expect(appHotkey(handled, hotkeys, run)).toBe(false);
});

test('push keys follow the key down and up; a shared global combination runs all', async () => {
  type Handler = { onmessage: (event: { shortcut: string; id: number; state: string }) => void };
  const registered: { shortcuts: string[]; handler: Handler }[] = [];
  const { calls } = fakeBackend({
    [PluginCommand.ShortcutRegister]: (args) => {
      registered.push(args as unknown as (typeof registered)[number]);
      return null;
    },
    [Command.SetPush]: () => null,
  });
  const run = vi.fn();
  const talk: HotkeyTarget = { type: 'source', source: 'mic', action: 'pushToTalk' };
  await bindGlobalHotkeys([...hotkeys, { target: talk, bindings: ['F1', 'F13'] }], run);
  expect(calls[0]?.command).toBe(PluginCommand.ShortcutUnregisterAll);
  expect(registered.map((r) => r.shortcuts)).toEqual([['F1'], ['CmdOrCtrl+Shift+R'], ['F13']]);
  const [f1, record, f13] = registered;
  f1?.handler.onmessage({ shortcut: 'F1', id: 1, state: 'Pressed' });
  f1?.handler.onmessage({ shortcut: 'F1', id: 1, state: 'Released' });
  record?.handler.onmessage({ shortcut: 'CmdOrCtrl+Shift+R', id: 2, state: 'Pressed' });
  f13?.handler.onmessage({ shortcut: 'F13', id: 3, state: 'Pressed' });
  await Promise.resolve();
  const pushes = argsOf(calls, Command.SetPush);
  expect(pushes).toEqual([
    { push: 'talk', source: 'mic', held: true },
    { push: 'talk', source: 'mic', held: false },
    { push: 'talk', source: 'mic', held: true },
  ]);
  expect(run.mock.calls).toEqual([[[intro, muteMusic]], [[start, stop]]]);
});
