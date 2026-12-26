import { listedScenes } from '$src/features/scenes/listedScenes';
import { StudioCanvas } from '$src/features/studio/StudioCanvas';
import { richSetup, verticalSetup } from '$tests/support/collection';

test('group scenes stay out of the scene list', () => {
  const { scenes } = richSetup();
  scenes.scenes.push({ id: 'g', name: 'Grupo', items: [], kind: 'group' });
  expect(listedScenes(scenes).map((s) => s.id)).toEqual(['s1', 's2', 's3']);
});

test('each canvas lists its own scenes', () => {
  const { scenes } = verticalSetup();
  expect(listedScenes(scenes).map((s) => s.id)).toEqual(['s1', 's2', 's3']);
  expect(listedScenes(scenes, StudioCanvas.Vertical).map((s) => s.id)).toEqual(['v1', 'v2']);
});
