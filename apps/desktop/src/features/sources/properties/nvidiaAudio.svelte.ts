import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

/** Whether the NVIDIA suppression method can be offered on this machine. */
export const nvidiaAudio = $state({ available: false });

export async function loadNvidiaAudio(): Promise<void> {
  nvidiaAudio.available = await call(Command.NvidiaAudioAvailable, {});
}
