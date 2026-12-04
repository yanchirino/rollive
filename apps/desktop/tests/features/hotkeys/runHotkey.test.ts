import { runHotkeys } from '$src/features/hotkeys/runHotkey';
import { previewDisplay } from '$src/features/canvas/previewDisplay.svelte';
import { recording } from '$src/features/recording/recordingStore.svelte';
import { replay } from '$src/features/replay/replayStore.svelte';
import { streaming } from '$src/features/streaming/streamingStore.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import { camera } from '$src/features/virtualCamera/virtualCameraStore.svelte';
import type { FrontendAction } from '$src/shared/bindings/FrontendAction';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { IDLE_RECORDING, IDLE_STREAMING, READY_CAMERA } from '$tests/support/statuses';

const live = { ...IDLE_RECORDING, active: true, startedAt: 1 };

function backend() {
  const current = richSetup();
  return fakeBackend({
    [Command.StartRecording]: () => live,
    [Command.StopRecording]: () => IDLE_RECORDING,
    [Command.SetRecordingPaused]: (args) => ({ ...live, paused: args.paused }),
    [Command.AddMarker]: () => null,
    [Command.SplitRecording]: () => null,
    [Command.StartStreaming]: () => ({ ...IDLE_STREAMING, active: true, startedAt: 1 }),
    [Command.StopStreaming]: () => IDLE_STREAMING,
    [Command.StartVirtualCamera]: () => ({ ...READY_CAMERA, active: true, state: 'active' }),
    [Command.StopVirtualCamera]: () => READY_CAMERA,
    [Command.ApplySceneCommand]: () => current,
    [Command.SetSourceAudio]: () => current,
    [Command.RunQuickTransition]: () => current,
    [Command.MediaHotkey]: () => null,
    [Command.StartReplayBuffer]: () => null,
    [Command.StopReplayBuffer]: () => null,
    [Command.SaveReplay]: () => 'clip.mp4',
    [Command.SetPreviewEnabled]: () => null,
  });
}

const front = (action: FrontendAction): HotkeyTarget => ({ type: 'frontend', action });
const sent = (calls: { command: string }[]) => calls.map((c) => c.command);

test('a pair sharing one combination runs only the half that applies', async () => {
  const { calls } = backend();
  const setup = richSetup();
  Object.assign(recording, IDLE_RECORDING);
  Object.assign(streaming, IDLE_STREAMING);
  const pair = [front('startRecording'), front('stopRecording')];
  await runHotkeys(pair, setup);
  expect(recording.active).toBe(true);
  await runHotkeys([front('pauseRecording'), front('unpauseRecording')], setup);
  await runHotkeys([front('pauseRecording'), front('unpauseRecording')], setup);
  await runHotkeys([front('addChapterMarker'), front('splitFile')], setup);
  await runHotkeys(pair, setup);
  await runHotkeys([front('addChapterMarker'), front('splitFile'), front('pauseRecording')], setup);
  await runHotkeys([front('startStreaming'), front('stopStreaming')], setup);
  await runHotkeys([front('forceStopStreaming')], setup);
  await runHotkeys([front('startStreaming')], { ...setup, kind: 'record' });
  await runHotkeys([front('startVirtualCamera'), front('stopVirtualCamera')], setup);
  await runHotkeys([front('stopVirtualCamera')], setup);
  expect(sent(calls)).toEqual([
    Command.StartRecording,
    Command.SetRecordingPaused,
    Command.SetRecordingPaused,
    Command.AddMarker,
    Command.SplitRecording,
    Command.StopRecording,
    Command.StartStreaming,
    Command.ApplyBroadcast,
    Command.StopStreaming,
    Command.StartVirtualCamera,
    Command.StopVirtualCamera,
  ]);
  expect(camera.status.active).toBe(false);
});

test('scenes, items, sources, quick transitions and studio mode act on their own target', async () => {
  const { calls } = backend();
  const setup = richSetup();
  studio.studioMode = true;
  await runHotkeys([front('transition')], setup);
  await runHotkeys([front('transition')], { ...setup, scenes: { ...setup.scenes, preview: null } });
  await runHotkeys([{ type: 'scene', scene: 's3' }], setup);
  await runHotkeys([{ type: 'item', scene: 's1', item: 'cam-item', action: 'hide' }], setup);
  await runHotkeys([{ type: 'item', scene: 's1', item: 'cam-item', action: 'show' }], setup);
  await runHotkeys([{ type: 'item', scene: 's1', item: 'gone', action: 'hide' }], setup);
  await runHotkeys([{ type: 'source', source: 'mic', action: 'mute' }], setup);
  await runHotkeys([{ type: 'source', source: 'mic', action: 'unmute' }], setup);
  await runHotkeys([{ type: 'source', source: 'mic', action: 'pushToTalk' }], setup);
  await runHotkeys([{ type: 'source', source: 'clip', action: 'mediaRestart' }], setup);
  await runHotkeys([{ type: 'quickTransition', quick: 'quick-black' }], setup);
  await runHotkeys([front('enableStudioMode'), front('disableStudioMode')], setup);
  expect(studio.studioMode).toBe(false);
  await runHotkeys([front('enableStudioMode')], setup);
  expect(studio.studioMode).toBe(true);
  expect(sceneCommands(calls)).toEqual([
    { op: 'take', scene: 's2' },
    { op: 'setPreview', scene: 's3' },
    { op: 'setVisible', scene: 's1', item: 'cam-item', visible: false },
    { op: 'setProgram', scene: 's1' },
  ]);
  expect(argsOf(calls, Command.SetSourceAudio)[0]).toMatchObject({
    source: 'mic',
    audio: { muted: true },
  });
  expect(argsOf(calls, Command.SetSourceAudio)).toHaveLength(1);
  expect(argsOf(calls, Command.MediaHotkey)[0]).toEqual({
    source: 'clip',
    action: 'mediaRestart',
  });
  expect(argsOf(calls, Command.RunQuickTransition)[0]).toEqual({
    id: 'quick-black',
  });
  expect(argsOf(calls, Command.SetStudioMode)).toEqual([{ enabled: false }, { enabled: true }]);
});

test('the replay buffer and the preview start and stop as pairs', async () => {
  const { calls } = backend();
  const base = richSetup();
  const enabled = {
    ...base,
    recording: { ...base.recording, replay: { ...base.recording.replay, enabled: true } },
  };
  const buffer = [front('startReplayBuffer'), front('stopReplayBuffer')];
  const preview = [front('enablePreview'), front('disablePreview')];
  await runHotkeys(buffer, base);
  await runHotkeys(buffer, enabled);
  expect(replay.stopped).toBe(true);
  await runHotkeys([front('saveReplay')], enabled);
  await runHotkeys(buffer, enabled);
  expect(replay.stopped).toBe(false);
  await runHotkeys([front('saveReplay')], enabled);
  await runHotkeys(preview, enabled);
  expect(previewDisplay.enabled).toBe(false);
  await runHotkeys(preview, enabled);
  expect(previewDisplay.enabled).toBe(true);
  expect(sent(calls)).toEqual([
    Command.StopReplayBuffer,
    Command.StartReplayBuffer,
    Command.SaveReplay,
    Command.SetPreviewEnabled,
    Command.SetPreviewEnabled,
  ]);
  expect(argsOf(calls, Command.SetPreviewEnabled)).toEqual([{ enabled: false }, { enabled: true }]);
});
