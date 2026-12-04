<script lang="ts">
  import { analyserFor } from './analyserFor';
  import { levelOf } from './levelOf';

  interface Props {
    track: MediaStreamTrack;
  }

  /** Speech rarely goes past a quarter of full scale. */
  const METER_GAIN = 4;

  let { track }: Props = $props();
  let level = $state(0);

  $effect(() => {
    // A clone keeps measuring while the guest's own track is muted.
    const probe = track.clone();
    probe.enabled = true;
    const { analyser, close } = analyserFor(new MediaStream([probe]));
    let frame = 0;
    const tick = () => {
      level = Math.min(1, levelOf(analyser) * METER_GAIN);
      frame = requestAnimationFrame(tick);
    };
    tick();
    return () => {
      cancelAnimationFrame(frame);
      close();
      probe.stop();
    };
  });
</script>

<div class="meter" role="meter" aria-valuemin={0} aria-valuemax={1} aria-valuenow={level}>
  <div class="fill" style:width="{level * 100}%"></div>
</div>

<style>
  .meter {
    height: 6px;
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
    overflow: hidden;
  }

  .fill {
    height: 100%;
    background: var(--color-success-default);
  }
</style>
