import type { SourceSize } from '$src/shared/bindings/SourceSize';
import { sourceSizes } from './sourceSizes';

export function currentSizes(): SourceSize[] {
  return [...sourceSizes].map(([source, { width, height }]) => ({ source, width, height }));
}
