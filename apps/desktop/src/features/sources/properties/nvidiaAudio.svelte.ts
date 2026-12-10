import { operate } from '$src/shared/ipc/operate';

/** Whether the NVIDIA suppression method can be offered on this machine. */
export const nvidiaAudio = $state({ available: false });

export async function loadNvidiaAudio(): Promise<void> {
  nvidiaAudio.available = await operate('nvidia_audio_available', {});
}
