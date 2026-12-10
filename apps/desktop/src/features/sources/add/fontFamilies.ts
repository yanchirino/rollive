import { operate } from '$src/shared/ipc/operate';
import type { FontFamily } from '$src/shared/bindings/FontFamily';

let families: Promise<FontFamily[]> | null = null;

/** Installed font families, discovered once per session because scanning the system is slow. */
export function fontFamilies(): Promise<FontFamily[]> {
  families ??= operate('list_fonts', {}).catch(() => {
    families = null;
    return [];
  });
  return families;
}
