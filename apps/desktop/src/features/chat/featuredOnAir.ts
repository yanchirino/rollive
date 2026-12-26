import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneId } from '$src/shared/bindings/SceneId';

/** Whether a visible featured-message source reaches a canvas on air, nested scenes included. */
export function featuredOnAir(collection: SceneCollection): boolean {
  const seen = new Set<SceneId>();
  const reaches = (sceneId: SceneId): boolean => {
    if (seen.has(sceneId)) return false;
    seen.add(sceneId);
    const scene = collection.scenes.find((s) => s.id === sceneId);
    return (scene?.items ?? []).some((item) => {
      if (!item.visible) return false;
      const kind = collection.sources.find((s) => s.id === item.source)?.kind;
      if (kind?.type === 'featuredMessage') return true;
      return (kind?.type === 'scene' || kind?.type === 'group') && reaches(kind.scene);
    });
  };
  return reaches(collection.program) || reaches(collection.vertical?.program ?? '');
}
