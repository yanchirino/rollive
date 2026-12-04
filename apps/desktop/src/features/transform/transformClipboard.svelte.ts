import type { Transform } from '$src/shared/bindings/Transform';

/** The transform, crop included, last copied from an item. */
export const transformClipboard = $state<{ copied: Transform | null }>({ copied: null });

export function copyTransform(t: Transform): void {
  transformClipboard.copied = { ...t, pending: null };
}
