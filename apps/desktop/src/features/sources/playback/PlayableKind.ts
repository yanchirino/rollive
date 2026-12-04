import type { SourceKind } from '$src/shared/bindings/SourceKind';

export type PlayableKind = Extract<SourceKind['type'], 'media' | 'slideshow'>;

export function playableKind(kind: SourceKind): PlayableKind | null {
  return kind.type === 'media' || kind.type === 'slideshow' ? kind.type : null;
}
