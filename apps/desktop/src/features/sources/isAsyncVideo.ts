import type { SourceKind } from '$src/shared/bindings/SourceKind';

const ASYNC_VIDEO: readonly SourceKind['type'][] = ['camera', 'media', 'remoteGuest'];

/** Sources that deliver frames on their own clock, the ones deinterlacing applies to. */
export function isAsyncVideo(kind: SourceKind): boolean {
  return ASYNC_VIDEO.includes(kind.type);
}
