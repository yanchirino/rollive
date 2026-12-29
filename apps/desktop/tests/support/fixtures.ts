import type { HardwareSettings } from '$src/shared/bindings/HardwareSettings';
import type { GuestSettings } from '$src/shared/bindings/GuestSettings';
import type { Destination } from '$src/shared/bindings/Destination';
import type { Setup } from '$src/shared/bindings/Setup';
import type { SetupKind } from '$src/shared/bindings/SetupKind';
import type { SetupSummary } from '$src/shared/bindings/SetupSummary';
import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';
import type { VideoSettings } from '$src/shared/bindings/VideoSettings';

export const video: VideoSettings = {
  baseWidth: 1920,
  baseHeight: 1080,
  outputWidth: 1920,
  outputHeight: 1080,
  frameRate: { num: 60, den: 1 },
  scaleFilter: 'bicubic',
  color: {
    format: 'nv12',
    space: 'bt709',
    range: 'partial',
    sdrWhiteNits: 300,
    hdrPeakNits: 1000,
  },
};

export const encoder = {
  family: 'x264' as const,
  rateControl: 'cbr' as const,
  bitrateKbps: 6000,
  useBuffer: false,
  bufferKbps: 6000,
  crf: 23,
  keyintS: 2,
  preset: 'veryfast' as const,
  profile: 'none' as const,
  tune: 'none' as const,
  options: '',
} satisfies VideoEncoderSettings;

/** What every GPU encoder family shares. */
export const hardwareEncoder: HardwareSettings = {
  codec: 'h264',
  rateControl: 'cbr',
  bitrateKbps: 6000,
  maxBitrateKbps: 6000,
  cqp: 20,
  keyintS: 2,
  profile: 'high',
  bframes: 2,
};

export function setup(name: string, kind: SetupKind = 'stream'): Setup {
  const sceneId = `${name}-scene`;
  return {
    version: 1,
    name,
    kind,
    video,
    audio: {
      sources: {},
      trackNames: ['', '', '', '', '', ''],
      options: { lowLatency: false, peakMeter: 'sample', meterDecay: 'fast' },
    },
    recording: {
      folder: '',
      quality: 'own',
      encoder: { ...encoder, bitrateKbps: 12000 },
      audioKbps: 192,
      container: 'hybridMov',
      splitMinutes: 0,
      splitMegabytes: 0,
      filenameFormat: '%CCYY-%MM-%DD %hh-%mm-%ss',
      allowSpaces: true,
      iso: false,
      replay: { enabled: false, seconds: 30, megabytes: 512, prefix: 'Repetición', suffix: '' },
      tracks: 1,
    },
    stream: {
      encoder,
      audioKbps: 160,
      dropThresholdMs: 700,
      pframeDropThresholdMs: 900,
      reconnect: { enabled: true, retryDelayS: 2, maxRetries: 25 },
      delay: { enabled: false, seconds: 20, preserve: true },
      vod: { enabled: false, track: 2 },
      dynamicBitrate: false,
    },
    destinations: [],
    broadcast: {
      title: '',
      categories: [],
      privacy: 'private',
      youtube: {
        latency: 'low',
        dvr: true,
        embed: true,
        recordFromStart: true,
        projection: 'rectangular',
        regionRule: 'blocked',
        regions: [],
        preview: false,
        delaySeconds: 0,
        thumbnail: null,
      },
    },
    guests: guestSettings(),
    transitions: {
      list: [
        {
          id: 'move',
          name: '',
          kind: {
            type: 'move',
            matched: { easing: { kind: 'inOut', function: 'cubic' }, curve: 0 },
            appearing: {
              path: { easing: { kind: 'inOut', function: 'cubic' }, curve: 0 },
              position: 'left',
              zoom: 0,
              fade: false,
            },
            disappearing: {
              path: { easing: { kind: 'inOut', function: 'cubic' }, curve: 0 },
              position: 'right',
              zoom: 0,
              fade: false,
            },
            switchPoint: 50,
          },
        },
        { id: 'fade', name: '', kind: { type: 'fade' } },
      ],
      current: 'fade',
      durationMs: 300,
      quick: [
        {
          id: 'quick-cut',
          transition: '00000000-0000-0000-0000-000000000000',
          durationMs: 300,
          toBlack: false,
        },
        { id: 'quick-fade', transition: 'fade', durationMs: 300, toBlack: false },
        { id: 'quick-black', transition: 'fade', durationMs: 300, toBlack: true },
      ],
    },
    hotkeys: [
      { target: { type: 'frontend', action: 'transition' }, bindings: ['Space'] },
      { target: { type: 'scene', scene: sceneId }, bindings: ['CmdOrCtrl+1'] },
      { target: { type: 'frontend', action: 'startRecording' }, bindings: ['CmdOrCtrl+Shift+R'] },
      { target: { type: 'frontend', action: 'stopRecording' }, bindings: ['CmdOrCtrl+Shift+R'] },
    ],
    projectors: [],
    scenes: {
      sources: [],
      scenes: [{ id: sceneId, name: 'Escena', items: [], kind: 'scene' }],
      program: sceneId,
      preview: null,
    },
    virtualCamera: { type: 'program' },
  };
}

export function summary(name: string, kind: SetupKind = 'stream'): SetupSummary {
  return { name, kind, scenes: 1, sources: 0, video, vertical: false };
}

/** An RTMP destination; tests set only what they look at. */
export function destination(
  fields: Pick<Destination, 'id' | 'platform' | 'name'> & Partial<Destination>,
): Destination {
  return {
    server: '',
    channel: '',
    protocol: 'rtmp',
    srt: { streamId: '', latencyMs: 120 },
    ...fields,
  };
}

const guestOptions = { returnFeed: true, mixMinus: true, iso: true };

export function guestSettings(enabled = false): GuestSettings {
  return {
    enabled,
    room: { waitingRoom: true, allowAudioOnly: false },
    slots: [guestOptions, guestOptions, guestOptions, guestOptions, guestOptions, guestOptions],
  };
}
