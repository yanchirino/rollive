import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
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
  apply(await call(Command.StartRecording, {}));
}

export async function stopRecording(): Promise<void> {
  apply(await call(Command.StopRecording, {}));
}

export async function setPaused(paused: boolean): Promise<void> {
  apply(await call(Command.SetRecordingPaused, { paused }));
}

let markers = 0;

/** Adds the next numbered chapter marker. */
export async function addMarker(): Promise<void> {
  markers += 1;
  await call(Command.AddMarker, { title: t('rec.markerTitle', { n: markers }) });
}

/** Continues the recording in a new file from the next keyframe. */
export async function splitRecording(): Promise<void> {
  await call(Command.SplitRecording, {});
}

/** Loads the current status and follows backend changes; returns the unsubscribe function. */
export async function watchRecording(): Promise<() => void> {
  apply(await call(Command.RecordingStatus, {}));
  return listen<RecordingStatus>(AppEvent['recording-status'], (event) => apply(event.payload));
}
