import { featuredOnAir } from '$src/features/chat/featuredOnAir';
import { FEATURED_DEFAULTS } from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';
import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import { sceneItem } from '$tests/support/sceneItem';
import { source } from '$tests/support/source';
import { FULL_FRAME } from '$tests/support/fullFrame';

const card = source('card', 'Destacado', { type: 'featuredMessage', ...FEATURED_DEFAULTS });
const showB = source('show-b', 'B', { type: 'scene', scene: 'B' });
const showA = source('show-a', 'A', { type: 'scene', scene: 'A' });

const collection = (items: Record<string, string[]>, hidden: string[] = []): SceneCollection => ({
  sources: [card, showB, showA],
  scenes: Object.entries(items).map(([id, shown]) => ({
    id,
    name: id,
    kind: 'scene' as const,
    items: shown.map((s) => sceneItem(s, FULL_FRAME, { visible: !hidden.includes(s) })),
  })),
  program: 'A',
  preview: null,
});

test('a featured-message source counts on program, also inside a nested scene', () => {
  expect(featuredOnAir(collection({ A: ['card'] }))).toBe(true);
  expect(featuredOnAir(collection({ A: ['show-b'], B: ['card'] }))).toBe(true);
});

test('hidden, off-program or cyclic scenes do not count', () => {
  expect(featuredOnAir(collection({ A: ['card'] }, ['card']))).toBe(false);
  expect(featuredOnAir(collection({ A: [], B: ['card'] }))).toBe(false);
  expect(featuredOnAir(collection({ A: ['show-b'], B: ['show-a'] }))).toBe(false);
});
