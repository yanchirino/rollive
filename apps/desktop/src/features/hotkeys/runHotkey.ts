import type { FrontendAction } from '$src/shared/bindings/FrontendAction';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import type { Setup } from '$src/shared/bindings/Setup';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { DEFAULT_SOURCE_AUDIO } from '../mixer/DEFAULT_SOURCE_AUDIO';
import {
  addMarker,
  recording,
  setPaused,
  splitRecording,
  startRecording,
  stopRecording,
} from '../recording/recordingStore.svelte';
import { previewDisplay, setPreviewEnabled } from '../canvas/previewDisplay.svelte';
import {
  replay,
  saveReplay,
  startReplayBuffer,
  stopReplayBuffer,
} from '../replay/replayStore.svelte';
import { selectScene, takeScene } from '../scenes/selectScene';
import { isStreaming } from '../setups/setupKinds';
import { applySceneCommand, setSourceAudio, setups } from '../setups/setupStore.svelte';
import { startStreaming, stopStreaming, streaming } from '../streaming/streamingStore.svelte';
import { studio, toggleStudioMode } from '../studio/studioStore.svelte';
import { camera, toggleCamera } from '../virtualCamera/virtualCameraStore.svelte';

/** What was running when the key went down, so both halves of a pair see the same state. */
interface Snapshot {
  streaming: boolean;
  recording: boolean;
  paused: boolean;
  camera: boolean;
  studioMode: boolean;
  replayStopped: boolean;
  preview: boolean;
}

function snapshot(): Snapshot {
  return {
    streaming: streaming.active,
    recording: recording.active,
    paused: recording.paused,
    camera: camera.status.active,
    studioMode: studio.studioMode,
    replayStopped: replay.stopped,
    preview: previewDisplay.enabled,
  };
}

async function runFrontend(action: FrontendAction, setup: Setup, was: Snapshot): Promise<void> {
  const { scenes } = setup;
  switch (action) {
    case 'startStreaming':
      if (isStreaming(setup.kind) && !was.streaming) await startStreaming();
      break;
    case 'stopStreaming':
    case 'forceStopStreaming':
      if (was.streaming) await stopStreaming();
      break;
    case 'startRecording':
      if (!was.recording) await startRecording();
      break;
    case 'stopRecording':
      if (was.recording) await stopRecording();
      break;
    case 'pauseRecording':
      if (was.recording && !was.paused) await setPaused(true);
      break;
    case 'unpauseRecording':
      if (was.recording && was.paused) await setPaused(false);
      break;
    case 'splitFile':
      if (was.recording) await splitRecording();
      break;
    case 'addChapterMarker':
      if (was.recording) await addMarker();
      break;
    case 'saveReplay':
      if (setup.recording.replay.enabled && !was.replayStopped) await saveReplay();
      break;
    case 'startVirtualCamera':
      if (!was.camera) await toggleCamera();
      break;
    case 'stopVirtualCamera':
      if (was.camera) await toggleCamera();
      break;
    case 'enableStudioMode':
      if (!was.studioMode) toggleStudioMode();
      break;
    case 'disableStudioMode':
      if (was.studioMode) toggleStudioMode();
      break;
    case 'transition':
      if (scenes.preview && scenes.preview !== scenes.program) await takeScene(scenes.preview);
      break;
    case 'startReplayBuffer':
      if (setup.recording.replay.enabled && was.replayStopped) await startReplayBuffer();
      break;
    case 'stopReplayBuffer':
      if (setup.recording.replay.enabled && !was.replayStopped) await stopReplayBuffer();
      break;
    case 'enablePreview':
      if (!was.preview) await setPreviewEnabled(true);
      break;
    case 'disablePreview':
      if (was.preview) await setPreviewEnabled(false);
      break;
  }
}

async function runTarget(target: HotkeyTarget, setup: Setup, was: Snapshot): Promise<void> {
  switch (target.type) {
    case 'frontend':
      return runFrontend(target.action, setup, was);
    case 'scene':
      return selectScene(target.scene);
    case 'quickTransition':
      setups.active = await call(Command.RunQuickTransition, { id: target.quick });
      return;
    case 'item': {
      const item = setup.scenes.scenes
        .find((s) => s.id === target.scene)
        ?.items.find((i) => i.id === target.item);
      const visible = target.action === 'show';
      if (!item || item.visible === visible) return;
      await applySceneCommand({ op: 'setVisible', scene: target.scene, item: item.id, visible });
      return;
    }
    case 'source': {
      const { source, action } = target;
      if (action === 'mute' || action === 'unmute') {
        const audio = setup.audio.sources[source] ?? DEFAULT_SOURCE_AUDIO;
        const muted = action === 'mute';
        if (audio.muted !== muted) await setSourceAudio(source, { ...audio, muted });
        return;
      }
      if (action === 'pushToTalk' || action === 'pushToMute') return;
      await call(Command.MediaHotkey, { source, action });
      return;
    }
  }
}

/** Runs every target of one press, each against the state from before the press. */
export async function runHotkeys(targets: readonly HotkeyTarget[], setup: Setup): Promise<void> {
  const was = snapshot();
  for (const target of targets) await runTarget(target, setup, was);
}
