import type { CodecProfile } from '$src/shared/bindings/CodecProfile';
import type { HardwareCodec } from '$src/shared/bindings/HardwareCodec';

export const CODEC_PROFILES: Record<HardwareCodec, readonly CodecProfile[]> = {
  h264: ['baseline', 'main', 'high'],
  hevc: ['main', 'main10'],
};

export const CODEC_PROFILE_NAMES: Record<CodecProfile, string> = {
  baseline: 'Baseline',
  main: 'Main',
  high: 'High',
  main10: 'Main 10',
};
