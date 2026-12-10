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
    active_setup: () => podcast,
    list_setups: () => [summary('Podcast'), summary('Nuevo setup')],
    create_setup: (args) => setup(String(args.name)),
    duplicate_setup: () => setup('Podcast copia'),
    activate_setup: (args) => setup(String(args.name)),
    import_setup: () => setup('Importado'),
    export_setup: () => null,
    ['apply_scene_command']: () => podcast,
    ['undo']: () => podcast,
    ['redo']: () => podcast,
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
  expect(argsOf(calls, 'create_setup')[0]).toEqual({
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
    'duplicate_setup',
    'list_setups',
    'activate_setup',
    'import_setup',
    'list_setups',
    'export_setup',
    'apply_scene_command',
    'undo',
    'redo',
  ]);
  expect(calls[0]?.args).toEqual({ name: 'Podcast', copyName: 'Podcast copia' });
});
