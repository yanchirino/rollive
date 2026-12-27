import { AppEvent } from '$src/shared/bindings/AppEvent';
import type { AudioSettings } from '$src/shared/bindings/AudioSettings';
import type { TransitionId } from '$src/shared/bindings/TransitionId';
import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { RecordingSettings } from '$src/shared/bindings/RecordingSettings';
import type { AudioOptions } from '$src/shared/bindings/AudioOptions';
import type { StreamSettings } from '$src/shared/bindings/StreamSettings';
import type { VideoSettings } from '$src/shared/bindings/VideoSettings';
import type { BroadcastInfo } from '$src/shared/bindings/BroadcastInfo';
import type { Setup } from '$src/shared/bindings/Setup';
import type { SetupSummary } from '$src/shared/bindings/SetupSummary';
import type { SceneCommand } from '$src/shared/bindings/SceneCommand';
import type { SetupKind } from '$src/shared/bindings/SetupKind';
import type { SourceAudio } from '$src/shared/bindings/SourceAudio';
import type { SourceId } from '$src/shared/bindings/SourceId';
import { listen } from '@tauri-apps/api/event';
import { operate } from '$src/shared/ipc/operate';
import { t } from '$src/shared/i18n/translator.svelte';

interface SetupState {
  list: SetupSummary[];
  active: Setup | null;
}

export const setups = $state<SetupState>({ list: [], active: null });

export async function refreshList(): Promise<void> {
  setups.list = await operate('list_setups', {});
}

export async function moveSetup(from: number, to: number): Promise<void> {
  const names = setups.list.map((s) => s.name);
  names.splice(to, 0, ...names.splice(from, 1));
  setups.list = await operate('order_setups', { names });
}

/** Loads the last active setup; returns whether one exists. */
export async function loadSetups(): Promise<boolean> {
  setups.active = await operate('active_setup', {});
  await refreshList();
  return setups.active !== null;
}

export function isNameTaken(name: string): boolean {
  return setups.list.some((s) => s.name === name.trim());
}

export async function createSetup(name: string, kind: SetupKind): Promise<void> {
  setups.active = await operate('create_setup', {
    name: name.trim(),
    kind,
    firstScene: t('setups.defaultScene'),
  });
  await refreshList();
}

export async function duplicateSetup(name: string): Promise<void> {
  await operate('duplicate_setup', { name, copyName: t('setups.copyName', { name }) });
  await refreshList();
}

export async function activateSetup(name: string): Promise<void> {
  setups.active = await operate('activate_setup', { name });
}

export async function renameSetup(from: string, to: string): Promise<void> {
  const renamed = await operate('rename_setup', { from, to });
  if (setups.active?.name === from) setups.active = renamed;
  await refreshList();
}

export async function deleteSetup(name: string): Promise<void> {
  await operate('delete_setup', { name });
  if (setups.active?.name === name) setups.active = null;
  await refreshList();
}

export async function setSetupKind(kind: SetupKind): Promise<void> {
  setups.active = await operate('set_setup_kind', { kind });
  await refreshList();
}

export async function importSetup(file: string): Promise<void> {
  await operate('import_setup', { file });
  await refreshList();
}

export async function exportSetup(name: string, file: string): Promise<void> {
  await operate('export_setup', { name, file });
}

export async function applySceneCommand(command: SceneCommand): Promise<void> {
  setups.active = await operate('apply_scene_command', { command });
}

export async function undo(): Promise<void> {
  setups.active = await operate('undo', {});
}

export async function redo(): Promise<void> {
  setups.active = await operate('redo', {});
}

export async function setSourceAudio(source: SourceId, audio: SourceAudio): Promise<void> {
  setups.active = await operate('set_source_audio', { source, audio });
}

export async function setTrackNames(names: AudioSettings['trackNames']): Promise<void> {
  setups.active = await operate('set_track_names', { names });
}

export async function setCurrentTransition(id: TransitionId): Promise<void> {
  setups.active = await operate('set_current_transition', { id });
}

export async function setTransitionDuration(ms: number): Promise<void> {
  setups.active = await operate('set_transition_duration', { ms });
}

export async function setHotkeys(hotkeys: Hotkey[]): Promise<void> {
  setups.active = await operate('set_hotkeys', { hotkeys });
}

export async function setOutput(output: {
  video: VideoSettings;
  recording: RecordingSettings;
  stream: StreamSettings;
  audio: AudioOptions;
}): Promise<void> {
  setups.active = await operate('set_output', output);
}

let queue: Promise<void> = Promise.resolve();

/** Quick consecutive edits run in order, each on the setup the previous one saved. */
function serial(task: (setup: Setup) => Promise<Setup>): Promise<void> {
  const run = queue.then(async () => {
    if (setups.active) setups.active = await task(setups.active);
  });
  queue = run.catch(() => undefined);
  return run;
}

/** Picks the shared destinations this setup streams to; applies at once while live. */
export function setDestinations(change: (current: string[]) => string[]): Promise<void> {
  return serial((setup) =>
    operate('set_streamed_destinations', { destinations: change(setup.destinations) }),
  );
}

/** Picks which destinations get the vertical canvas instead of the main one. */
export function setVerticalDestinations(change: (current: string[]) => string[]): Promise<void> {
  return serial((setup) =>
    operate('set_vertical_destinations', {
      destinations: change(setup.verticalDestinations ?? []),
    }),
  );
}

export function setBroadcast(change: (current: BroadcastInfo) => BroadcastInfo): Promise<void> {
  return serial((setup) => operate('set_broadcast', { broadcast: change(setup.broadcast) }));
}

/** Follows setup changes made outside the webview, such as a remote control panel. */
export function watchSetup(): Promise<() => void> {
  return listen<Setup>(AppEvent['setup-changed'], (event) => {
    setups.active = event.payload;
  });
}
