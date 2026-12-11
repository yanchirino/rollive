import type { Source } from '$src/shared/bindings/Source';
import type { SourceKind } from '$src/shared/bindings/SourceKind';
import type { Transform } from '$src/shared/bindings/Transform';

type PagedKind = Extract<SourceKind, { type: 'chat' | 'featuredMessage' }>;

/** The kind of a source whose page re-lays out at any size, so resizing changes the page. */
export function pagedKind(source: Source | undefined): PagedKind | null {
  const kind = source?.kind;
  return kind?.type === 'chat' || kind?.type === 'featuredMessage' ? kind : null;
}

/** Moves the scale a resize gave an unboxed item into its page size, leaving the scale at 1. */
export function pageResize(
  kind: PagedKind,
  transform: Transform,
): { kind: PagedKind; transform: Transform } | null {
  if (transform.bounds !== 'none') return null;
  const width = Math.max(1, Math.round(kind.width * Math.abs(transform.scaleX)));
  const height = Math.max(1, Math.round(kind.height * Math.abs(transform.scaleY)));
  if (width === kind.width && height === kind.height) return null;
  return {
    kind: { ...kind, width, height },
    transform: {
      ...transform,
      scaleX: Math.sign(transform.scaleX) || 1,
      scaleY: Math.sign(transform.scaleY) || 1,
    },
  };
}
