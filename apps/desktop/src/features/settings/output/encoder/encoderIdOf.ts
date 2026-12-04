import type { EncoderId } from '$src/shared/bindings/EncoderId';
import type { HardwareCodec } from '$src/shared/bindings/HardwareCodec';
import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';

const BY_CODEC = {
  videoToolbox: { h264: 'videoToolboxH264', hevc: 'videoToolboxHevc' },
  nvenc: { h264: 'nvencH264', hevc: 'nvencHevc' },
  qsv: { h264: 'qsvH264', hevc: 'qsvHevc' },
  amf: { h264: 'amfH264', hevc: 'amfHevc' },
  vaapi: { h264: 'vaapiH264', hevc: 'vaapiHevc' },
} as const satisfies Record<string, Record<HardwareCodec, EncoderId>>;

/** The concrete encoder the settings belong to. */
export function encoderIdOf(encoder: VideoEncoderSettings): EncoderId {
  if (encoder.family === 'x264' || encoder.family === 'proRes') {
    return encoder.family;
  }
  return BY_CODEC[encoder.family][encoder.codec];
}
