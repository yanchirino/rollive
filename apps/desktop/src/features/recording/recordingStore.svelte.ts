import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import { t } from '$src/shared/i18n/translator.svelte';
import type { RecordingStatus } from '$src/shared/bindings/RecordingStatus';

export const recording = $state<RecordingStatus>({
  active: false,
  paused: false,
  startedAt: null,
  files: [],
  fallback: false,
  slowDisk: false,
});

function apply(status: RecordingStatus): void {
  Object.assign(recording, status);
}

export async function startRecording(): Promise<void> {
  apply(await operate('start_recording', {}));
}

export async function stopRecording(): Promise<void> {
  apply(await operate('stop_recording', {}));
}

export async function setPaused(paused: boolean): Promise<void> {
  apply(await operate('set_recording_paused', { paused }));
}

let markers = 0;

/** Adds the next numbered chapter marker. */
export async function addMarker(): Promise<void> {
  markers += 1;
  await operate('add_marker', { title: t('rec.markerTitle', { n: markers }) });
}

/** Continues the recording in a new file from the next keyframe. */
export async function splitRecording(): Promise<void> {
  await operate('split_recording', {});
}

/** Loads the current status and follows backend changes; returns the unsubscribe function. */
export async function watchRecording(): Promise<() => void> {
  apply(await operate('recording_status', {}));
  return listen<RecordingStatus>(AppEvent['recording-status'], (event) => apply(event.payload));
}
