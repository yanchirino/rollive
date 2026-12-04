import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneId } from '$src/shared/bindings/SceneId';
import type { SourceKind } from '$src/shared/bindings/SourceKind';

function nestedScene(kind: SourceKind | undefined): SceneId | null {
  return kind?.type === 'scene' || kind?.type === 'group' ? kind.scene : null;
}

/** Whether showing `child` inside `parent` would make a scene show itself, directly or through
 * other scenes and groups; mirrors the scene crate's check so such choices are never offered. */
export function wouldCycle(collection: SceneCollection, parent: SceneId, child: SceneId): boolean {
  const seen = new Set<SceneId>();
  const pending = [child];
  for (let scene = pending.pop(); scene !== undefined; scene = pending.pop()) {
    if (scene === parent) return true;
    if (seen.has(scene)) continue;
    seen.add(scene);
    for (const item of collection.scenes.find((s) => s.id === scene)?.items ?? []) {
      const kind = collection.sources.find((s) => s.id === item.source)?.kind;
      const nested = nestedScene(kind);
      if (nested !== null) pending.push(nested);
    }
  }
  return false;
}
