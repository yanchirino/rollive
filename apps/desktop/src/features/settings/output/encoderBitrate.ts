import type { Setup } from '$src/shared/bindings/Setup';
import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';

/** Target bitrate of the encoder; ProRes has none. */
export function bitrateOf(encoder: VideoEncoderSettings): number {
  return encoder.family === 'proRes' ? 0 : encoder.bitrateKbps;
}

/** The encoder recordings use: the streaming one unless they have their own quality. */
export function recordingEncoder(setup: Pick<Setup, 'recording' | 'stream'>): VideoEncoderSettings {
  return setup.recording.quality === 'sameAsStream'
    ? setup.stream.encoder
    : setup.recording.encoder;
}
