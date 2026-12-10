import { operate } from '$src/shared/ipc/operate';
import type { RecordingInfo } from '$src/shared/bindings/RecordingInfo';
import type { StorageInfo } from '$src/shared/bindings/StorageInfo';

interface LibraryState {
  list: RecordingInfo[];
  storage: StorageInfo;
}

export const library = $state<LibraryState>({ list: [], storage: { freeBytes: 0, totalBytes: 0 } });

export async function loadLibrary(): Promise<void> {
  const [list, storage] = await Promise.all([
    operate('list_recordings', {}),
    operate('recordings_storage', {}),
  ]);
  library.list = list;
  library.storage = storage;
}

export function thumbnailOf(info: RecordingInfo): Promise<string> {
  return operate('recording_thumbnail', { path: info.path, modifiedMs: info.modifiedMs });
}

export async function deleteRecording(info: RecordingInfo): Promise<void> {
  await operate('delete_recording', { info: { path: info.path, folder: info.folder } });
  await loadLibrary();
}

export function exportRecording(info: RecordingInfo, destination: string): Promise<null> {
  return operate('export_recording', { path: info.path, destination });
}
