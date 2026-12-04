import { Command } from '$src/shared/ipc/Command';
import {
  activateSetup,
  applySceneCommand,
  createSetup,
  duplicateSetup,
  exportSetup,
  importSetup,
  isNameTaken,
  loadSetups,
  redo,
  setups,
  undo,
} from '$src/features/setups/setupStore.svelte';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { setup, summary } from '$tests/support/fixtures';

const podcast = setup('Podcast');

function backend() {
  return fakeBackend({
    [Command.ActiveSetup]: () => podcast,
    [Command.ListSetups]: () => [summary('Podcast'), summary('Nuevo setup')],
    [Command.CreateSetup]: (args) => setup(String(args.name)),
    [Command.DuplicateSetup]: () => setup('Podcast copia'),
    [Command.ActivateSetup]: (args) => setup(String(args.name)),
    [Command.ImportSetup]: () => setup('Importado'),
    [Command.ExportSetup]: () => null,
    [Command.ApplySceneCommand]: () => podcast,
    [Command.Undo]: () => podcast,
    [Command.Redo]: () => podcast,
  });
}

test('loads active setup and list', async () => {
  backend();
  await loadSetups();
  expect(setups.active?.name).toBe('Podcast');
  expect(setups.list.map((s) => s.name)).toEqual(['Podcast', 'Nuevo setup']);
});

test('creates with trimmed name, kind and localized first scene', async () => {
  const { calls } = backend();
  await loadSetups();
  expect(isNameTaken(' Podcast ')).toBe(true);
  await createSetup(' Charla ', 'call');
  expect(argsOf(calls, Command.CreateSetup)[0]).toEqual({
    name: 'Charla',
    kind: 'call',
    firstScene: 'Escena',
  });
  expect(setups.active?.name).toBe('Charla');
});

test('forwards every setup action', async () => {
  const { calls } = backend();
  await duplicateSetup('Podcast');
  await activateSetup('Juego');
  await importSetup('/tmp/a.rollive');
  await exportSetup('Podcast', '/tmp/b.rollive');
  await applySceneCommand({ op: 'addScene', name: 'B', items: [] });
  await undo();
  await redo();
  expect(calls.map((c) => c.command)).toEqual([
    Command.DuplicateSetup,
    Command.ListSetups,
    Command.ActivateSetup,
    Command.ImportSetup,
    Command.ListSetups,
    Command.ExportSetup,
    Command.ApplySceneCommand,
    Command.Undo,
    Command.Redo,
  ]);
  expect(calls[0]?.args).toEqual({ name: 'Podcast', copyName: 'Podcast copia' });
});
