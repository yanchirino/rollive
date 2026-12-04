import { outputOfKind } from '$src/features/virtualCamera/outputOfKind';
import { setup } from '$tests/support/fixtures';

test('scene and source outputs start on the first one and need one to exist', () => {
  const { scenes } = setup('A');
  expect(outputOfKind('program', scenes)).toEqual({ type: 'program' });
  expect(outputOfKind('scene', scenes)).toEqual({ type: 'scene', id: 'A-scene' });
  expect(outputOfKind('source', scenes)).toBeNull();
  expect(outputOfKind('scene', { ...scenes, scenes: [] })).toBeNull();
});
