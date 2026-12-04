import type { SceneId } from '$src/shared/bindings/SceneId';
import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
import type { SourceId } from '$src/shared/bindings/SourceId';
import type { Transform } from '$src/shared/bindings/Transform';

export interface CopiedItem {
  scene: SceneId;
  item: SceneItemId;
  source: SourceId;
  transform: Transform;
}
