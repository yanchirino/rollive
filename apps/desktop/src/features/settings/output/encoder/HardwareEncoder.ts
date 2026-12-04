import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';

/** The GPU encoder families, which share their rate control, profile and B-frame settings. */
export type HardwareEncoder = Extract<
  VideoEncoderSettings,
  { family: 'nvenc' | 'qsv' | 'amf' | 'vaapi' }
>;
