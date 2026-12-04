import type { SourceSize } from '$src/shared/bindings/SourceSize';
import { applySceneCommand, setups } from '../../setups/setupStore.svelte';

/** Items saved in an older layout wait for their source's size; once it arrives, converts them. */
export async function resolveLegacy(sizes: readonly SourceSize[]): Promise<void> {
  const scenes = setups.active?.scenes;
  const sized = new Set(sizes.map((s) => s.source));
  const waiting = scenes?.scenes.some((scene) =>
    scene.items.some((item) => item.transform.pending !== null && sized.has(item.source)),
  );
  if (waiting) await applySceneCommand({ op: 'resolveLegacy', sizes: [...sizes] });
}
