import { operate } from '$src/shared/ipc/operate';

const CONFIRM_MS = 2000;

/** `stopped` is set when the buffer was stopped by hand; it stays off until started again. */
export const replay = $state({ saved: false, stopped: false });
let reset: ReturnType<typeof setTimeout> | undefined;

/** Saves the buffered seconds and briefly flags success for the header button. */
export async function saveReplay(): Promise<void> {
  await operate('save_replay', {});
  replay.saved = true;
  clearTimeout(reset);
  reset = setTimeout(() => (replay.saved = false), CONFIRM_MS);
}

export async function startReplayBuffer(): Promise<void> {
  await operate('start_replay_buffer', {});
  replay.stopped = false;
}

export async function stopReplayBuffer(): Promise<void> {
  await operate('stop_replay_buffer', {});
  replay.stopped = true;
}
