import type { Source } from '$src/shared/bindings/Source';
import { NO_DEINTERLACE } from './noDeinterlace';

/** A source without filters. */
export const source = (id: string, name: string, kind: Source['kind']): Source => ({
  id,
  name,
  kind,
  filters: [],
  deinterlace: NO_DEINTERLACE,
});
