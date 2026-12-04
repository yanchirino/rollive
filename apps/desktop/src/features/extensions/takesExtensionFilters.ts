import type { SourceKind } from '$src/shared/bindings/SourceKind';

/** Sources whose pictures reach the compositor as pixels, the only ones extension filters see. */
const PIXEL_SOURCES: readonly SourceKind['type'][] = [
  'image',
  'text',
  'display',
  'window',
  'application',
  'game',
  'camera',
  'remoteGuest',
  'extension',
];

export function takesExtensionFilters(kind: SourceKind): boolean {
  return PIXEL_SOURCES.includes(kind.type);
}
