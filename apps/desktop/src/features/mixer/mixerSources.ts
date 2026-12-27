import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
import type { Setup } from '$src/shared/bindings/Setup';
import type { Source } from '$src/shared/bindings/Source';
import { programScene } from '../scenes/programScene';
import { hasAudio } from './hasAudio';

/** The sound sources of the program scene: the mixer follows the output it controls. */
export function mixerSources(setup: Setup): { source: Source; item: SceneItemId }[] {
  return (programScene(setup.scenes)?.items ?? []).flatMap((item) => {
    const source = setup.scenes.sources.find((s) => s.id === item.source);
    return source && hasAudio(source.kind, source.id) ? [{ source, item: item.id }] : [];
  });
}
