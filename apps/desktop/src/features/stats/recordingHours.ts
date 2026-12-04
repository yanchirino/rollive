import { BYTES_PER_KBIT, SECONDS_PER_HOUR } from '$src/shared/units/units';

/** Hours of recording that fit in `freeBytes` at `videoKbps`. */
export function recordingHours(freeBytes: number, videoKbps: number): number {
  if (videoKbps <= 0) return 0;
  return Math.floor(freeBytes / (videoKbps * BYTES_PER_KBIT) / SECONDS_PER_HOUR);
}
