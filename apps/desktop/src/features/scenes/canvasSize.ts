import type { SceneId } from '$src/shared/bindings/SceneId';
import type { Setup } from '$src/shared/bindings/Setup';
import type { Size } from '../transform/Size';

/** The size of the canvas `scene` is composed on. */
export function canvasSize({ scenes, video }: Setup, scene: SceneId): Size {
  const { vertical } = scenes;
  if (vertical && scenes.scenes.find((s) => s.id === scene)?.kind === 'vertical') {
    return { width: vertical.width, height: vertical.height };
  }
  return { width: video.baseWidth, height: video.baseHeight };
}
