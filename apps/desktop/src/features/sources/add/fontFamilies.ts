import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import type { FontFamily } from '$src/shared/bindings/FontFamily';

let families: Promise<FontFamily[]> | null = null;

/** Installed font families, discovered once per session because scanning the system is slow. */
export function fontFamilies(): Promise<FontFamily[]> {
  families ??= call(Command.ListFonts, {}).catch(() => {
    families = null;
    return [];
  });
  return families;
}
