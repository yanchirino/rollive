import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
import type { Transform } from '$src/shared/bindings/Transform';
import type { Size } from './Size';

export interface MovedItem {
  id: SceneItemId;
  transform: Transform;
  source: Size | undefined;
}
