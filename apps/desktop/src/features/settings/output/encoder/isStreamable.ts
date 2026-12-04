import type { EncoderId } from '$src/shared/bindings/EncoderId';

/** ProRes is an intermediate codec no streaming service accepts. */
export function isStreamable(id: EncoderId): boolean {
  return id !== 'proRes';
}
