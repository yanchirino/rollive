import { runHotkeys } from '$src/features/hotkeys/runHotkey';
import { previewDisplay } from '$src/features/canvas/previewDisplay.svelte';
import { recording } from '$src/features/recording/recordingStore.svelte';
import { replay } from '$src/features/replay/replayStore.svelte';
import { streaming } from '$src/features/streaming/streamingStore.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import { camera } from '$src/features/virtualCamera/virtualCameraStore.svelte';
import type { FrontendAction } from '$src/shared/bindings/FrontendAction';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import { argsOf, fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { IDLE_RECORDING, IDLE_STREAMING, READY_CAMERA } from '$tests/support/statuses';

const live = { ...IDLE_RECORDING, active: true, startedAt: 1 };

function backend() {
  const current = richSetup();
  return fakeBackend({
    ['start_recording']: () => live,
    ['stop_recording']: () => IDLE_RECORDING,
    ['set_recording_paused']: (args) => ({ ...live, paused: args.paused }),
    ['add_marker']: () => null,
    ['split_recording']: () => null,
    ['start_streaming']: () => ({ ...IDLE_STREAMING, active: true, startedAt: 1 }),
    ['stop_streaming']: () => IDLE_STREAMING,
    ['start_virtual_camera']: () => ({ ...READY_CAMERA, active: true, state: 'active' }),
    ['stop_virtual_camera']: () => READY_CAMERA,
    ['apply_scene_command']: () => current,
    ['set_source_audio']: () => current,
    ['run_quick_transition']: () => current,
    ['media_hotkey']: () => null,
    ['start_replay_buffer']: () => null,
    ['stop_replay_buffer']: () => null,
    ['save_replay']: () => 'clip.mp4',
    ['set_preview_enabled']: () => null,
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
    'start_recording',
    'set_recording_paused',
    'set_recording_paused',
    'add_marker',
    'split_recording',
    'stop_recording',
    'start_streaming',
    'apply_broadcast',
    'send_thumbnail',
    'stop_streaming',
    'live_status',
    'start_virtual_camera',
    'stop_virtual_camera',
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
  expect(argsOf(calls, 'set_source_audio')[0]).toMatchObject({
    source: 'mic',
    audio: { muted: true },
  });
  expect(argsOf(calls, 'set_source_audio')).toHaveLength(1);
  expect(argsOf(calls, 'media_hotkey')[0]).toEqual({
    source: 'clip',
    action: 'mediaRestart',
  });
  expect(argsOf(calls, 'run_quick_transition')[0]).toEqual({
    id: 'quick-black',
  });
  expect(argsOf(calls, 'set_studio_mode')).toEqual([{ enabled: false }, { enabled: true }]);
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
    'stop_replay_buffer',
    'start_replay_buffer',
    'save_replay',
    'set_preview_enabled',
    'set_preview_enabled',
  ]);
  expect(argsOf(calls, 'set_preview_enabled')).toEqual([{ enabled: false }, { enabled: true }]);
});
