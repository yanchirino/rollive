import type { SceneItem } from '$src/shared/bindings/SceneItem';
import type { Transform } from '$src/shared/bindings/Transform';

/** A scene item with default compositing; its id is `<source>-item` unless overridden. */
export function sceneItem(
  source: string,
  transform: Transform,
  overrides: Partial<SceneItem> = {},
): SceneItem {
  return {
    id: `${source}-item`,
    source,
    transform,
    visible: true,
    locked: false,
    scaleFilter: 'disable',
    blendMode: 'normal',
    blendMethod: 'default',
    showTransition: null,
    hideTransition: null,
    ...overrides,
  };
}
