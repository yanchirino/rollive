import type { RecordingInfo } from '$src/shared/bindings/RecordingInfo';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import type { StorageInfo } from '$src/shared/bindings/StorageInfo';

interface LibraryState {
  list: RecordingInfo[];
  storage: StorageInfo;
}

export const library = $state<LibraryState>({ list: [], storage: { freeBytes: 0, totalBytes: 0 } });

export async function loadLibrary(): Promise<void> {
  const [list, storage] = await Promise.all([
    call(Command.ListRecordings, {}),
    call(Command.RecordingsStorage, {}),
  ]);
  library.list = list;
  library.storage = storage;
}

export function thumbnailOf(info: RecordingInfo): Promise<string> {
  return call(Command.RecordingThumbnail, { path: info.path, modifiedMs: info.modifiedMs });
}

export async function deleteRecording(info: RecordingInfo): Promise<void> {
  await call(Command.DeleteRecording, { info: { path: info.path, folder: info.folder } });
  await loadLibrary();
}

export function exportRecording(info: RecordingInfo, destination: string): Promise<null> {
  return call(Command.ExportRecording, { path: info.path, destination });
}
