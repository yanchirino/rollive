<script lang="ts">
  import { onDestroy } from 'svelte';
  import { ThrottledValue } from '$src/shared/time/ThrottledValue.svelte';
  import type { MeterChannel } from './MeterChannel';
  import type { MeterColors } from './MeterColors';
  import { COMPACT_METER, type MeterSize } from './MeterSize';
  import { METER_TEXT_INTERVAL_MS } from './METER_TEXT_INTERVAL_MS';
  import { drawMeter } from './drawMeter';
  import { meterHeight } from './meterGeometry';
  import { METER_MAX_DB, METER_MIN_DB } from './meterScale';
  import { silentChannel } from './meterBallistics';
  import { readMeterColors } from './readMeterColors';

  interface Props {
    channels: readonly MeterChannel[] | undefined;
    size?: MeterSize;
  }

  let { channels, size = COMPACT_METER }: Props = $props();
  let canvas = $state<HTMLCanvasElement>();
  let width = $state(0);
  let colors: MeterColors | undefined;
  const shown = $derived(channels?.length ? channels : [silentChannel(), silentChannel()]);
  const height = $derived(meterHeight(shown.length, size));
  const loudest = new ThrottledValue(METER_MIN_DB, METER_TEXT_INTERVAL_MS);

  $effect(() => loudest.push(Math.max(...shown.map((c) => c.peak))));
  onDestroy(loudest.cancel);

  $effect(() => {
    const context = width > 0 ? canvas?.getContext('2d') : null;
    if (!canvas || !context) return;
    colors ??= readMeterColors(canvas);
    const ratio = window.devicePixelRatio;
    const pixelWidth = Math.round(width * ratio);
    const pixelHeight = Math.round(height * ratio);
    if (canvas.width !== pixelWidth) canvas.width = pixelWidth;
    if (canvas.height !== pixelHeight) canvas.height = pixelHeight;
    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    drawMeter(context, shown, colors, width, size);
  });
</script>

<div
  class="meter"
  role="meter"
  aria-valuemin={METER_MIN_DB}
  aria-valuemax={METER_MAX_DB}
  aria-valuenow={loudest.current}
>
  <canvas bind:this={canvas} bind:clientWidth={width} style:height="{height}px"></canvas>
</div>

<style>
  canvas {
    display: block;
    width: 100%;
  }
</style>
