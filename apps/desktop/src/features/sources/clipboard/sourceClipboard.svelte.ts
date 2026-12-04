import type { Scene } from '$src/shared/bindings/Scene';
import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
import { applySceneCommand, setups } from '../../setups/setupStore.svelte';
import { wouldCycle } from '../../scenes/wouldCycle';
import { commitTransforms } from '../../transform/commitTransforms';
import type { CopiedItem } from './CopiedItem';

/** Items copied from a scene, bottom to top, so pasting keeps their stacking. */
export const sourceClipboard = $state<{ items: CopiedItem[] }>({ items: [] });

export function copyItems(scene: Scene, ids: readonly SceneItemId[]): void {
  sourceClipboard.items = scene.items
    .filter((item) => ids.includes(item.id))
    .map((item) => ({
      scene: scene.id,
      item: item.id,
      source: item.source,
      transform: item.transform,
    }));
}

function itemsOf(collection: SceneCollection | undefined, scene: Scene['id']) {
  return collection?.scenes.find((s) => s.id === scene)?.items ?? [];
}

function pastable(collection: SceneCollection, target: Scene['id'], copy: CopiedItem): boolean {
  const kind = collection.sources.find((s) => s.id === copy.source)?.kind;
  if (!kind) return false;
  if (kind.type === 'group')
    return !itemsOf(collection, target).some((i) => i.source === copy.source);
  return kind.type !== 'scene' || !wouldCycle(collection, target, kind.scene);
}

/** Places the copied sources themselves in `target`, each where its copy was. A group already
 * shown in `target`, or a scene that would end up inside itself, is skipped. */
export async function pasteReferences(target: Scene): Promise<void> {
  const before = itemsOf(setups.active?.scenes, target.id).map((i) => i.id);
  const placed: CopiedItem[] = [];
  for (const copy of sourceClipboard.items) {
    const collection = setups.active?.scenes;
    if (!collection || !pastable(collection, target.id, copy)) continue;
    await applySceneCommand({ op: 'addReference', scene: target.id, source: copy.source });
    placed.push(copy);
  }
  const added = itemsOf(setups.active?.scenes, target.id).filter((i) => !before.includes(i.id));
  await commitTransforms(
    target.id,
    added.flatMap((item, n) => {
      const copy = placed[n];
      return copy ? [{ item: item.id, transform: copy.transform }] : [];
    }),
  );
}

/** Places independent copies of the copied items' sources in `target`. */
export async function pasteDuplicates(target: Scene): Promise<void> {
  for (const copy of sourceClipboard.items) {
    if (!itemsOf(setups.active?.scenes, copy.scene).some((i) => i.id === copy.item)) continue;
    await applySceneCommand({
      op: 'duplicate',
      scene: copy.scene,
      item: copy.item,
      into: target.id,
    });
  }
}
