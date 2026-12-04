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
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { t } from '$src/shared/i18n/translator.svelte';

interface SetupState {
  list: SetupSummary[];
  active: Setup | null;
}

export const setups = $state<SetupState>({ list: [], active: null });

async function refreshList(): Promise<void> {
  setups.list = await call(Command.ListSetups, {});
}

/** Loads the last active setup; returns whether one exists. */
export async function loadSetups(): Promise<boolean> {
  setups.active = await call(Command.ActiveSetup, {});
  await refreshList();
  return setups.active !== null;
}

export function isNameTaken(name: string): boolean {
  return setups.list.some((s) => s.name === name.trim());
}

export async function createSetup(name: string, kind: SetupKind): Promise<void> {
  setups.active = await call(Command.CreateSetup, {
    name: name.trim(),
    kind,
    firstScene: t('setups.defaultScene'),
  });
  await refreshList();
}

export async function duplicateSetup(name: string): Promise<void> {
  await call(Command.DuplicateSetup, { name, copyName: t('setups.copyName', { name }) });
  await refreshList();
}

export async function activateSetup(name: string): Promise<void> {
  setups.active = await call(Command.ActivateSetup, { name });
}

export async function renameSetup(from: string, to: string): Promise<void> {
  const renamed = await call(Command.RenameSetup, { from, to });
  if (setups.active?.name === from) setups.active = renamed;
  await refreshList();
}

export async function deleteSetup(name: string): Promise<void> {
  await call(Command.DeleteSetup, { name });
  if (setups.active?.name === name) setups.active = null;
  await refreshList();
}

export async function setSetupKind(kind: SetupKind): Promise<void> {
  setups.active = await call(Command.SetSetupKind, { kind });
  await refreshList();
}

export async function importSetup(file: string): Promise<void> {
  await call(Command.ImportSetup, { file });
  await refreshList();
}

export async function exportSetup(name: string, file: string): Promise<void> {
  await call(Command.ExportSetup, { name, file });
}

export async function applySceneCommand(command: SceneCommand): Promise<void> {
  setups.active = await call(Command.ApplySceneCommand, { command });
}

export async function undo(): Promise<void> {
  setups.active = await call(Command.Undo, {});
}

export async function redo(): Promise<void> {
  setups.active = await call(Command.Redo, {});
}

export async function setSourceAudio(source: SourceId, audio: SourceAudio): Promise<void> {
  setups.active = await call(Command.SetSourceAudio, { source, audio });
}

export async function setTrackNames(names: AudioSettings['trackNames']): Promise<void> {
  setups.active = await call(Command.SetTrackNames, { names });
}

export async function setCurrentTransition(id: TransitionId): Promise<void> {
  setups.active = await call(Command.SetCurrentTransition, { id });
}

export async function setTransitionDuration(ms: number): Promise<void> {
  setups.active = await call(Command.SetTransitionDuration, { ms });
}

export async function setHotkeys(hotkeys: Hotkey[]): Promise<void> {
  setups.active = await call(Command.SetHotkeys, { hotkeys });
}

export async function setOutput(output: {
  video: VideoSettings;
  recording: RecordingSettings;
  stream: StreamSettings;
  audio: AudioOptions;
}): Promise<void> {
  setups.active = await call(Command.SetOutput, output);
}

/** Picks the shared destinations this setup streams to; applies at once while live. */
export async function setDestinations(destinations: string[]): Promise<void> {
  setups.active = await call(Command.SetStreamedDestinations, { destinations });
}

export async function setBroadcast(broadcast: BroadcastInfo): Promise<void> {
  setups.active = await call(Command.SetBroadcast, { broadcast });
}

/** Follows setup changes made outside the webview, such as a remote control panel. */
export function watchSetup(): Promise<() => void> {
  return listen<Setup>(AppEvent['setup-changed'], (event) => {
    setups.active = event.payload;
  });
}
