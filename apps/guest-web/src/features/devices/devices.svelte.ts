import { atSourceMaximum } from '../session/atSourceMaximum';
import { peerLink } from '../session/peerLink';
import { DeviceKind } from './DeviceKind';
import { prefs } from './prefs';

interface DevicesState {
  local: MediaStream | null;
  mics: MediaDeviceInfo[];
  speakers: MediaDeviceInfo[];
  cameras: MediaDeviceInfo[];
  micId: string;
  cameraId: string;
  speakerId: string;
  micOn: boolean;
  camOn: boolean;
  audioOnly: boolean;
  noMedia: boolean;
}

const kept = prefs.read();

export const devices = $state<DevicesState>({
  local: null,
  mics: [],
  speakers: [],
  cameras: [],
  micId: kept.micId,
  cameraId: kept.cameraId,
  speakerId: kept.speakerId,
  micOn: true,
  camOn: true,
  audioOnly: false,
  noMedia: false,
});

/** `ideal` keeps working when a remembered device was unplugged. */
function wanted(id: string): MediaTrackConstraints | boolean {
  return id ? { deviceId: { ideal: id } } : true;
}

function applyEnabled(stream: MediaStream): void {
  for (const track of stream.getAudioTracks()) track.enabled = devices.micOn;
  for (const track of stream.getVideoTracks()) track.enabled = devices.camOn;
}

export async function refreshDevices(): Promise<void> {
  const all = await navigator.mediaDevices.enumerateDevices();
  devices.mics = all.filter((d) => d.kind === DeviceKind.Mic);
  devices.speakers = all.filter((d) => d.kind === DeviceKind.Speaker);
  devices.cameras = all.filter((d) => d.kind === DeviceKind.Camera);
}

export function release(): void {
  devices.local?.getTracks().forEach((track) => track.stop());
  devices.local = null;
}

export async function acquire(audioOnly: boolean = devices.audioOnly): Promise<void> {
  release();
  devices.audioOnly = audioOnly;
  try {
    const stream = await navigator.mediaDevices.getUserMedia({
      audio: wanted(devices.micId),
      video: audioOnly ? false : wanted(devices.cameraId),
    });
    await atSourceMaximum(stream);
    applyEnabled(stream);
    devices.local = stream;
    devices.noMedia = false;
    await refreshDevices();
  } catch {
    devices.noMedia = true;
  }
}

/** Swaps one device without renegotiating, so the guest's slot in the scene never blinks. */
async function swap(kind: 'audio' | 'video', id: string): Promise<void> {
  const local = devices.local;
  if (!local) return;
  const fresh = await navigator.mediaDevices.getUserMedia({ [kind]: { deviceId: { exact: id } } });
  await atSourceMaximum(fresh);
  applyEnabled(fresh);
  const [track] = kind === 'audio' ? fresh.getAudioTracks() : fresh.getVideoTracks();
  if (!track) return;
  const others = local.getTracks().filter((t) => t.kind !== kind);
  local
    .getTracks()
    .filter((t) => t.kind === kind)
    .forEach((t) => t.stop());
  devices.local = new MediaStream([...others, track]);
  const sender = peerLink.peer?.getSenders().find((s) => s.track?.kind === kind);
  await sender?.replaceTrack(track);
}

export async function choose(kind: DeviceKind, id: string): Promise<void> {
  switch (kind) {
    case DeviceKind.Mic:
      devices.micId = id;
      prefs.save({ micId: id });
      await swap('audio', id);
      break;
    case DeviceKind.Camera:
      devices.cameraId = id;
      prefs.save({ cameraId: id });
      await swap('video', id);
      break;
    case DeviceKind.Speaker:
      devices.speakerId = id;
      prefs.save({ speakerId: id });
      break;
  }
}

export function toggleMic(): void {
  devices.micOn = !devices.micOn;
  if (devices.local) applyEnabled(devices.local);
}

export function toggleCam(): void {
  devices.camOn = !devices.camOn;
  if (devices.local) applyEnabled(devices.local);
}

export function hasCamera(): boolean {
  return (devices.local?.getVideoTracks().length ?? 0) > 0;
}
