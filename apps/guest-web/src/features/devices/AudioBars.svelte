<script lang="ts">
  import { analyserFor } from './analyserFor';

  interface Props {
    stream: MediaStream;
    bars?: number;
  }

  let { stream, bars = 31 }: Props = $props();
  let canvas = $state<HTMLCanvasElement | null>(null);

  $effect(() => {
    const ctx = canvas?.getContext('2d');
    if (!canvas || !ctx || stream.getAudioTracks().length === 0) return;
    const { analyser, close } = analyserFor(stream);
    const levels = new Uint8Array(analyser.frequencyBinCount);
    const color = getComputedStyle(canvas).color;
    let frame = 0;
    const draw = () => {
      const { width, height } = canvas as HTMLCanvasElement;
      analyser.getByteFrequencyData(levels);
      ctx.clearRect(0, 0, width, height);
      ctx.fillStyle = color;
      const slot = width / bars;
      for (let i = 0; i < bars; i += 1) {
        // Mirrored around the centre, louder bands in the middle, like a radio visualiser.
        const band = levels[Math.abs(i - (bars - 1) / 2) | 0] ?? 0;
        const bar = Math.max(slot / 2, (band / 255) * height);
        ctx.fillRect(i * slot + slot / 4, (height - bar) / 2, slot / 2, bar);
      }
      frame = requestAnimationFrame(draw);
    };
    draw();
    return () => {
      cancelAnimationFrame(frame);
      close();
    };
  });
</script>

<canvas bind:this={canvas} class="bars" width="372" height="160" aria-hidden="true"></canvas>

<style>
  .bars {
    color: var(--color-accent-default);
  }
</style>
