import type { SceneId } from '$src/shared/bindings/SceneId';

/** The scene whose own transition is being edited, if any. */
export const sceneTransitionDialog = $state<{ scene: SceneId | null }>({ scene: null });

export function openSceneTransition(scene: SceneId): void {
  sceneTransitionDialog.scene = scene;
}

export function closeSceneTransition(): void {
  sceneTransitionDialog.scene = null;
}
