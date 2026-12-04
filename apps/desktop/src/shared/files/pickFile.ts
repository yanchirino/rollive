import { open } from '@tauri-apps/plugin-dialog';

/** Asks for one existing file with one of `extensions`; null when cancelled. */
export function pickFile(extensions: readonly string[], name = ''): Promise<string | null> {
  return open({
    multiple: false,
    directory: false,
    filters: [{ name, extensions: [...extensions] }],
  });
}
