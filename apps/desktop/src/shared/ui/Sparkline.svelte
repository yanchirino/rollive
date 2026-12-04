<script lang="ts">
  interface Props {
    values: readonly number[];
  }

  let { values }: Props = $props();
  const WIDTH = 140;
  const HEIGHT = 24;

  const points = $derived.by(() => {
    const max = Math.max(...values, 1);
    const step = WIDTH / Math.max(values.length - 1, 1);
    return values.map((v, i) => `${i * step},${HEIGHT - (v / max) * HEIGHT}`).join(' ');
  });
</script>

<svg class="spark" viewBox="0 0 {WIDTH} {HEIGHT}" preserveAspectRatio="none" aria-hidden="true">
  <polyline {points} />
</svg>

<style>
  .spark {
    width: 100%;
    height: 24px;
  }

  polyline {
    fill: none;
    stroke: var(--color-text-tertiary);
    stroke-width: 1.5;
    vector-effect: non-scaling-stroke;
  }
</style>
