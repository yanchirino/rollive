/** Ranges the encoder settings accept, as the backend validates them. */
export const EncoderLimits = {
  MinKbps: 50,
  MaxSoftwareKbps: 10_000_000,
  MaxHardwareKbps: 300_000,
  MaxCrf: 51,
  MinCqp: 1,
  MaxCqp: 51,
  MaxQuality: 100,
  MinWindowMs: 100,
  MaxWindowMs: 10_000,
  MaxKeyintS: 20,
  MaxHardwareKeyintS: 10,
  MaxBframes: 4,
} as const;
