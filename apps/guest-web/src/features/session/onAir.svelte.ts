import type { OnAir } from '$src/bindings/OnAir';

export const onAir = $state<OnAir>({ live: false, recording: false });

export function setOnAir(next: OnAir): void {
  onAir.live = next.live;
  onAir.recording = next.recording;
}
