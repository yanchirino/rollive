<script lang="ts">
  import { TRACK_COUNT } from './TRACK_COUNT';

  interface Props {
    /** Bit `n` set = track `n + 1` checked. */
    value: number;
    label: (track: number) => string;
    onchange: (value: number) => void;
  }

  let { value, label, onchange }: Props = $props();
  const tracks = Array.from({ length: TRACK_COUNT }, (_, i) => i);
</script>

<span class="tracks">
  {#each tracks as track (track)}
    <input
      type="checkbox"
      checked={(value & (1 << track)) !== 0}
      aria-label={label(track + 1)}
      onchange={() => onchange(value ^ (1 << track))}
    />
  {/each}
</span>

<style>
  .tracks {
    display: flex;
    gap: var(--space-sm);
    justify-content: space-between;
  }
</style>
