import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import type { SourceId } from '$src/shared/bindings/SourceId';
import type { SourceLevel } from '$src/shared/bindings/SourceLevel';
import type { Held } from './Held';
import type { MeterChannel } from './MeterChannel';
import { follow } from './meterBallistics';
import { meterDecayRates } from './meterDecayRates';
import { setups } from '../setups/setupStore.svelte';

/** Each source's meter after ballistics, one entry per stereo channel. */
export const levels = $state<Record<SourceId, MeterChannel[]>>({});
const held: Record<SourceId, Held[]> = {};
const updated: Record<SourceId, number> = {};

export function applyLevels(update: readonly SourceLevel[], now = performance.now()): void {
  const decay = meterDecayRates[setups.active?.audio.options.meterDecay ?? 'fast'];
  for (const level of update) {
    const elapsed = now - (updated[level.source] ?? now);
    const previous = held[level.source];
    const next = level.peakDb.map((peak, channel) =>
      follow(previous?.[channel], peak, level.inputPeakDb[channel] ?? peak, now, decay, elapsed),
    );
    held[level.source] = next;
    updated[level.source] = now;
    levels[level.source] = next.map((h) => h.channel);
  }
}

/** Subscribes to backend meter updates; returns the unsubscribe function. */
export async function watchLevels(): Promise<() => void> {
  return listen<SourceLevel[]>(AppEvent['audio-levels'], (event) => applyLevels(event.payload));
}
