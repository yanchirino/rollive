import type { GuestMessage } from '$src/bindings/GuestMessage';
import type { RoomError } from '$src/bindings/RoomError';
import type { ServerMessage } from '$src/bindings/ServerMessage';
import { addChat } from '../chat/chat.svelte';
import { devices, release } from '../devices/devices.svelte';
import { AUDIO_MAX_BITRATE } from './AUDIO_MAX_BITRATE';
import { EndReason } from './EndReason';
import { STUN_SERVERS } from './STUN_SERVERS';
import { VIDEO_MAX_BITRATE } from './VIDEO_MAX_BITRATE';
import { SessionPhase } from './SessionPhase';
import { gathered } from './gathered';
import { guestToken } from './guestToken';
import { type JoinDetails, lastJoin } from './lastJoin';
import { setOnAir } from './onAir.svelte';
import { parseServerMessage } from './parseServerMessage';
import { peerLink } from './peerLink';
import { RECONNECT_DELAYS_MS } from './RECONNECT_DELAYS_MS';
import { signalingUrl } from './signalingUrl';

interface SessionState {
  phase: SessionPhase;
  end: EndReason;
  refused: RoomError | null;
  remote: MediaStream | null;
  /** Tracks join the same stream later, so whether it carries a picture is kept apart. */
  remoteVideo: boolean;
  studio: string;
}

export const session = $state<SessionState>({
  phase: SessionPhase.Form,
  end: EndReason.Left,
  refused: null,
  remote: null,
  remoteVideo: false,
  studio: '',
});

let socket: WebSocket | null = null;

function send(message: GuestMessage): void {
  socket?.send(JSON.stringify(message));
}

function dropPeer(): void {
  peerLink.peer?.close();
  peerLink.peer = null;
  session.remote = null;
  session.remoteVideo = false;
}

/** The guest's slot is laid out at its camera's size, so bandwidth costs frame rate instead. */
async function keepResolution(connection: RTCPeerConnection): Promise<void> {
  for (const sender of connection.getSenders()) {
    if (sender.track?.kind !== 'video') continue;
    const parameters = sender.getParameters();
    parameters.degradationPreference = 'maintain-resolution';
    await sender.setParameters(parameters).catch(() => undefined);
  }
}

async function negotiate(): Promise<void> {
  dropPeer();
  const connection = new RTCPeerConnection({ iceServers: STUN_SERVERS });
  peerLink.peer = connection;
  const local = devices.local;
  for (const track of local?.getTracks() ?? []) {
    connection.addTransceiver(track, {
      streams: local ? [local] : [],
      sendEncodings: [
        { maxBitrate: track.kind === 'video' ? VIDEO_MAX_BITRATE : AUDIO_MAX_BITRATE },
      ],
    });
  }
  connection.addEventListener('track', (event) => {
    // A track the studio sent without a stream still has to reach the page.
    const stream = event.streams[0] ?? session.remote ?? new MediaStream();
    if (!event.streams[0]) stream.addTrack(event.track);
    session.remote = stream;
    session.remoteVideo = stream.getVideoTracks().length > 0;
  });
  await connection.setLocalDescription(await connection.createOffer());
  await keepResolution(connection);
  await gathered(connection);
  // The guest may have left, or been readmitted, while candidates were gathered.
  if (peerLink.peer !== connection) return;
  send({ type: 'offer', sdp: connection.localDescription?.sdp ?? '' });
}

function finish(reason: EndReason): void {
  lastJoin.clear();
  const closing = socket;
  socket = null;
  dropPeer();
  closing?.close();
  release();
  setOnAir({ live: false, recording: false });
  session.end = reason;
  session.phase = SessionPhase.Ended;
}

async function receive(message: ServerMessage): Promise<void> {
  switch (message.type) {
    case 'waiting':
      session.phase = SessionPhase.Waiting;
      break;
    case 'admitted':
      session.phase = SessionPhase.Live;
      await negotiate();
      break;
    case 'answer':
      await peerLink.peer?.setRemoteDescription({ type: 'answer', sdp: message.sdp });
      break;
    case 'refused':
      lastJoin.clear();
      session.refused = message.reason;
      session.phase = SessionPhase.Form;
      break;
    case 'removed':
      finish(session.phase === SessionPhase.Waiting ? EndReason.Denied : EndReason.Removed);
      break;
    case 'chat':
      addChat(message.author, message.text, false);
      break;
    case 'onAir':
      setOnAir(message);
      break;
  }
}

function connect(details: JoinDetails, attempt: number): void {
  const current = new WebSocket(signalingUrl(location));
  socket = current;
  let retries = attempt;
  current.addEventListener('open', () =>
    send({ type: 'join', ...details, agent: navigator.userAgent, token: guestToken() }),
  );
  current.addEventListener('message', (event: MessageEvent<string>) => {
    retries = 0;
    const message = parseServerMessage(event.data);
    if (message) void receive(message);
  });
  current.addEventListener('close', () => {
    if (socket !== current || session.phase === SessionPhase.Form) return;
    dropPeer();
    session.phase = SessionPhase.Reconnecting;
    const delay = RECONNECT_DELAYS_MS[Math.min(retries, RECONNECT_DELAYS_MS.length - 1)];
    setTimeout(() => {
      if (socket === current) connect(details, retries + 1);
    }, delay);
  });
}

export function join(name: string, audioOnly: boolean): void {
  session.refused = null;
  lastJoin.save({ name, audioOnly });
  connect({ name, audioOnly }, 0);
}

/** Back to the join page, ready to enter again. */
export function restart(): void {
  session.refused = null;
  session.phase = SessionPhase.Form;
}

export function sendChat(text: string): void {
  const trimmed = text.trim();
  if (!trimmed) return;
  send({ type: 'chat', text: trimmed });
  addChat(null, trimmed, true);
}

export function leave(): void {
  finish(EndReason.Left);
}
