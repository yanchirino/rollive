import {
  pasteDuplicates,
  pasteReferences,
  sourceClipboard,
} from '$src/features/sources/clipboard/sourceClipboard.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { sceneItem } from '$tests/support/sceneItem';
import { source } from '$tests/support/source';
import { FULL_FRAME } from '$tests/support/fullFrame';

const transform = FULL_FRAME;

test('pasting skips a group already shown, a scene that would hold itself and missing items', async () => {
  const current = richSetup();
  const [a, b] = current.scenes.scenes;
  current.scenes.sources.push(
    source('grp', 'Grupo 1', { type: 'group', scene: 'g1', width: 0, height: 0 }),
    source('show-a', 'Escena A', { type: 'scene', scene: 's1' }),
  );
  a?.items.push(sceneItem('grp', transform));
  setups.active = current;
  const backend = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  sourceClipboard.items = [
    { scene: 's2', item: 'gone', source: 'grp', transform },
    { scene: 's2', item: 'gone', source: 'show-a', transform },
    { scene: 's2', item: 'gone', source: 'deleted', transform },
  ];
  await pasteReferences(at(current.scenes.scenes, 0));
  await pasteDuplicates(b as never);
  expect(sceneCommands(backend.calls)).toEqual([]);
  sourceClipboard.items = [];
});
