import { chat } from '$src/features/chat/chat.svelte';
import { devices } from '$src/features/devices/devices.svelte';
import { EndReason } from '$src/features/session/EndReason';
import { SessionPhase } from '$src/features/session/SessionPhase';
import { onAir } from '$src/features/session/onAir.svelte';
import { peerLink } from '$src/features/session/peerLink';
import { session } from '$src/features/session/session.svelte';
import { FakePeer, FakeSocket, grant, installFakes, sound, tones } from './fakes';

/** Every store back to a fresh page, with media granted. */
export function resetPage(): void {
  localStorage.clear();
  sessionStorage.clear();
  Object.assign(session, {
    phase: SessionPhase.Form,
    end: EndReason.Left,
    refused: null,
    remote: null,
    remoteVideo: false,
    studio: '',
  });
  Object.assign(devices, {
    local: null,
    micId: '',
    cameraId: '',
    speakerId: '',
    micOn: true,
    camOn: true,
    audioOnly: false,
    noMedia: false,
  });
  Object.assign(chat, { entries: [], open: false, unread: false });
  Object.assign(onAir, { live: false, recording: false });
  peerLink.peer = null;
  FakeSocket.last = null;
  FakePeer.last = null;
  sound.level = 0;
  tones.length = 0;
  installFakes(grant);
}
