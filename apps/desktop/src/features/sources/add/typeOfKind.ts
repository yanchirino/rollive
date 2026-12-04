import type { SourceKind } from '$src/shared/bindings/SourceKind';
import type { SourceTypeId } from './SourceTypeId';

/** Which grid choice an existing source belongs to. */
export function typeOfKind(kind: SourceKind): SourceTypeId {
  switch (kind.type) {
    case 'audioOutput':
      return kind.app === null ? 'audioOutput' : 'appAudio';
    case 'application':
      return 'display';
    case 'game':
      return 'window';
    case 'group':
      return 'scene';
    default:
      return kind.type;
  }
}
