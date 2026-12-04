import type { Source } from '$src/shared/bindings/Source';
import type { SourceId } from '$src/shared/bindings/SourceId';
import type { Size } from '../../transform/Size';
import { sourceSizes } from './sourceSizes';

/** A group measures its items' extent; other sources measure the frames they deliver. */
export function sizeOf(source: SourceId, sources: readonly Source[]): Size | undefined {
  const kind = sources.find((s) => s.id === source)?.kind;
  if (kind?.type === 'group') return { width: kind.width, height: kind.height };
  return sourceSizes.get(source);
}
