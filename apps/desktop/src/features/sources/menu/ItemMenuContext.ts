import type { Scene } from '$src/shared/bindings/Scene';
import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneItem } from '$src/shared/bindings/SceneItem';
import type { Size } from '../../transform/Size';

export interface ItemMenuContext {
  collection: SceneCollection;
  scene: Scene;
  item: SceneItem;
  canvas: Size;
}
