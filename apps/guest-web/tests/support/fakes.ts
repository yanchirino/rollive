/** Browser media and networking APIs that jsdom lacks, recording what the page does with them. */
export class FakeTrack {
  stopped = false;
  enabled = true;
  applied: MediaTrackConstraints | null = null;
  constructor(readonly kind: 'audio' | 'video') {}
  getCapabilities(): MediaTrackCapabilities {
    return this.kind === 'video'
      ? { width: { max: 3840 }, height: { max: 2160 }, frameRate: { max: 60 } }
      : { sampleRate: { max: 96000 }, channelCount: { max: 2 } };
  }
  applyConstraints(constraints: MediaTrackConstraints): Promise<void> {
    this.applied = constraints;
    return Promise.resolve();
  }
  clone(): FakeTrack {
    return new FakeTrack(this.kind);
  }
  stop(): void {
    this.stopped = true;
  }
}

export class FakeStream {
  tracks: FakeTrack[];
  constructor(tracks?: FakeTrack[]) {
    this.tracks = tracks ?? [new FakeTrack('audio'), new FakeTrack('video')];
  }
  getTracks(): FakeTrack[] {
    return this.tracks;
  }
  getAudioTracks(): FakeTrack[] {
    return this.tracks.filter((t) => t.kind === 'audio');
  }
  getVideoTracks(): FakeTrack[] {
    return this.tracks.filter((t) => t.kind === 'video');
  }
  addTrack(track: FakeTrack): void {
    this.tracks.push(track);
  }
}

export class FakeSocket extends EventTarget {
  static last: FakeSocket | null = null;
  sent: unknown[] = [];
  closed = false;
  constructor(public url: string) {
    super();
    FakeSocket.last = this;
  }
  send(text: string): void {
    this.sent.push(JSON.parse(text));
  }
  close(): void {
    this.closed = true;
  }
  drop(): void {
    this.dispatchEvent(new Event('close'));
  }
  open(): void {
    this.dispatchEvent(new Event('open'));
  }
  receive(message: unknown): void {
    this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(message) }));
  }
}

export class FakeSender {
  parameters: RTCRtpSendParameters = {
    encodings: [],
    transactionId: '',
    codecs: [],
    headerExtensions: [],
    rtcp: {},
  };
  constructor(public track: FakeTrack) {}
  getParameters(): RTCRtpSendParameters {
    return this.parameters;
  }
  setParameters(parameters: RTCRtpSendParameters): Promise<void> {
    this.parameters = parameters;
    return Promise.resolve();
  }
  replaceTrack(track: FakeTrack): Promise<void> {
    this.track = track;
    return Promise.resolve();
  }
}

export class FakePeer extends EventTarget {
  static last: FakePeer | null = null;
  iceGatheringState = 'gathering';
  localDescription: { sdp: string } | null = null;
  remote: unknown = null;
  added: RTCRtpTransceiverInit[] = [];
  senders: FakeSender[] = [];
  closed = false;
  constructor() {
    super();
    FakePeer.last = this;
  }
  addTransceiver(track: FakeTrack, init: RTCRtpTransceiverInit): void {
    this.added.push(init);
    this.senders.push(new FakeSender(track));
  }
  getSenders(): FakeSender[] {
    return this.senders;
  }
  createOffer(): Promise<{ type: string; sdp: string }> {
    return Promise.resolve({ type: 'offer', sdp: 'v=0' });
  }
  setLocalDescription(description: { sdp: string }): Promise<void> {
    this.localDescription = description;
    setTimeout(() => {
      this.iceGatheringState = 'complete';
      this.dispatchEvent(new Event('icegatheringstatechange'));
    });
    return Promise.resolve();
  }
  setRemoteDescription(description: unknown): Promise<void> {
    this.remote = description;
    return Promise.resolve();
  }
  close(): void {
    this.closed = true;
  }
  /** The studio sending its program back. */
  feed(stream: FakeStream): void {
    const event = new Event('track');
    Object.assign(event, { streams: [stream], track: stream.getTracks()[0] });
    this.dispatchEvent(event);
  }
}

/** What every analyser reports, so tests can make the guest "speak". */
export const sound = { level: 0 };

class FakeNode {
  connect<T>(next: T): T {
    return next;
  }
  disconnect(): void {}
}

class FakeAnalyser extends FakeNode {
  fftSize = 256;
  frequencyBinCount = 128;
  getByteFrequencyData(data: Uint8Array): void {
    data.fill(Math.round(sound.level * 255));
  }
  getFloatTimeDomainData(data: Float32Array): void {
    data.fill(sound.level);
  }
}

class FakeOscillator extends FakeNode {
  frequency = { value: 0 };
  started = false;
  start(): void {
    this.started = true;
  }
  stop(): void {}
  addEventListener(_type: string, listener: () => void): void {
    listener();
  }
}

export const tones: FakeOscillator[] = [];

class FakeAudioContext {
  state = 'suspended';
  currentTime = 0;
  resume(): Promise<void> {
    this.state = 'running';
    return Promise.resolve();
  }
  createMediaStreamSource(): FakeNode {
    return new FakeNode();
  }
  createAnalyser(): FakeAnalyser {
    return new FakeAnalyser();
  }
  createOscillator(): FakeOscillator {
    const oscillator = new FakeOscillator();
    tones.push(oscillator);
    return oscillator;
  }
  createGain(): FakeNode & { gain: { value: number } } {
    return Object.assign(new FakeNode(), { gain: { value: 1 } });
  }
  createMediaStreamDestination(): { stream: FakeStream } {
    return { stream: new FakeStream([]) };
  }
}

export const DEVICES = [
  { deviceId: 'mic-1', kind: 'audioinput', label: 'MacBook Pro Microphone' },
  { deviceId: 'mic-2', kind: 'audioinput', label: '' },
  { deviceId: 'spk-1', kind: 'audiooutput', label: 'MacBook Pro Speakers' },
  { deviceId: 'cam-1', kind: 'videoinput', label: 'FaceTime HD' },
  { deviceId: 'cam-2', kind: 'videoinput', label: 'Studio Display' },
];

/** Program frames the page is waiting for; `deliver` hands each waiting video a new one. */
export const frames = {
  waiting: new Map<number, VideoFrameRequestCallback>(),
  next: 1,
  deliver(): void {
    const due = [...this.waiting.values()];
    this.waiting.clear();
    for (const callback of due) callback(0, {} as VideoFrameCallbackMetadata);
  },
};

export function installFakes(media: (constraints: MediaStreamConstraints) => Promise<FakeStream>) {
  Object.defineProperty(navigator, 'mediaDevices', {
    configurable: true,
    value: {
      getUserMedia: vi.fn(media),
      enumerateDevices: vi.fn(() => Promise.resolve(DEVICES)),
    },
  });
  vi.stubGlobal('WebSocket', FakeSocket);
  vi.stubGlobal('RTCPeerConnection', FakePeer);
  vi.stubGlobal('MediaStream', FakeStream);
  vi.stubGlobal('AudioContext', FakeAudioContext);
  vi.stubGlobal(
    'fetch',
    vi.fn(() => Promise.resolve({ json: () => Promise.resolve({ name: 'Podcast' }) })),
  );
  HTMLMediaElement.prototype.play = () => Promise.resolve();
  HTMLMediaElement.prototype.pause = () => undefined;
  frames.waiting.clear();
  HTMLVideoElement.prototype.requestVideoFrameCallback = (callback) => {
    const id = frames.next++;
    frames.waiting.set(id, callback);
    return id;
  };
  HTMLVideoElement.prototype.cancelVideoFrameCallback = (id) => void frames.waiting.delete(id);
}

/** A stream that hands out fresh tracks of the kinds asked for. */
export function grant(constraints: MediaStreamConstraints): Promise<FakeStream> {
  const tracks: FakeTrack[] = [];
  if (constraints.audio) tracks.push(new FakeTrack('audio'));
  if (constraints.video) tracks.push(new FakeTrack('video'));
  return Promise.resolve(new FakeStream(tracks));
}
