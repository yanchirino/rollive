import { wouldCycle } from '$src/features/scenes/wouldCycle';
import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import { sceneItem } from '$tests/support/sceneItem';
import { source } from '$tests/support/source';
import { FULL_FRAME } from '$tests/support/fullFrame';

const scene = (id: string, items: string[]) => ({
  id,
  name: id,
  kind: 'scene' as const,
  items: items.map((item) => sceneItem(item, FULL_FRAME)),
});
const nested = (id: string, shown: string) => source(id, id, { type: 'scene', scene: shown });

/** A shows B, B shows C. */
const chain: SceneCollection = {
  sources: [nested('show-b', 'B'), nested('show-c', 'C')],
  scenes: [scene('A', ['show-b']), scene('B', ['show-c']), scene('C', [])],
  program: 'A',
  preview: null,
};

test('a scene never ends up inside itself, directly or through others', () => {
  expect(wouldCycle(chain, 'A', 'A')).toBe(true);
  expect(wouldCycle(chain, 'B', 'A')).toBe(true);
  expect(wouldCycle(chain, 'C', 'A')).toBe(true);
  expect(wouldCycle(chain, 'A', 'C')).toBe(false);
  expect(wouldCycle(chain, 'C', 'B')).toBe(true);
});
