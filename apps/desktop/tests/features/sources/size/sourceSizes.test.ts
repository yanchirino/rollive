import { AppEvent } from '$src/shared/bindings/AppEvent';
import { sourceSizes, watchSourceSizes } from '$src/features/sources/size/sourceSizes';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { at } from '$tests/support/at';
import { richSetup } from '$tests/support/collection';
import { resolveLegacy } from '$src/features/sources/size/resolveLegacy';
import { setups } from '$src/features/setups/setupStore.svelte';

type RunCallback = (id: number, data: { event: string; payload: unknown[] }) => void;

test('loads the sizes known now and follows later changes', async () => {
  let handler = 0;
  fakeBackend({
    [Command.SourceSizes]: () => [{ source: 'cam', width: 1920, height: 1440 }],
    [PluginCommand.EventListen]: (args) => {
      handler = Number(args.handler);
      return 1;
    },
  });
  await watchSourceSizes();
  expect(sourceSizes.get('cam')).toEqual({ width: 1920, height: 1440 });
  const runCallback = (Reflect.get(window, '__TAURI_INTERNALS__') as { runCallback: RunCallback })
    .runCallback;
  runCallback(handler, {
    event: AppEvent['source-sizes'],
    payload: [{ source: 'screen', width: 3024, height: 1964 }],
  });
  expect(sourceSizes.get('cam')).toBeUndefined();
  expect(sourceSizes.get('screen')).toEqual({ width: 3024, height: 1964 });
});

test('items saved in an older layout convert once their source has a size', async () => {
  const current = richSetup();
  const scene = at(current.scenes.scenes, 0);
  const waiting = at(scene.items, 0);
  waiting.transform = {
    ...waiting.transform,
    pending: { cropInBox: true, rotatedAroundCenter: false },
  };
  setups.active = current;
  const backend = fakeBackend({
    [Command.SourceSizes]: () => [{ source: 'mic', width: 1, height: 1 }],
    [Command.ApplySceneCommand]: () => current,
    [PluginCommand.EventListen]: () => 1,
  });
  await watchSourceSizes();
  const sent = () => sceneCommands(backend.calls);
  expect(sent()).toEqual([]);
  const sizes = [{ source: 'cam', width: 640, height: 480 }];
  await resolveLegacy(sizes);
  expect(sent()).toEqual([{ op: 'resolveLegacy', sizes }]);
  setups.active = null;
});
