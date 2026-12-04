import { listedScenes } from '$src/features/scenes/listedScenes';
import { richSetup } from '$tests/support/collection';

test('group scenes stay out of the scene list', () => {
  const { scenes } = richSetup();
  scenes.scenes.push({ id: 'g', name: 'Grupo', items: [], kind: 'group' });
  expect(listedScenes(scenes).map((s) => s.id)).toEqual(['s1', 's2', 's3']);
});
