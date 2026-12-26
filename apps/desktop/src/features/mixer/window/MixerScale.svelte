<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import type { ScaleMark } from './ScaleMark';

  interface Props {
    marks: readonly ScaleMark[];
  }

  let { marks }: Props = $props();
</script>

<div class="scale" aria-hidden="true">
  {#each marks as mark (mark.at)}
    <span class="mark {mark.tone}" style:left="{mark.at * PERCENT}%">{mark.label}</span>
  {/each}
</div>

<style>
  .scale {
    position: relative;
    height: 22px;
    color: var(--color-text-tertiary);
    font: 400 10px/1.2 var(--font-mono);
  }

  .mark {
    position: absolute;
    top: 8px;
    transform: translateX(-50%);
  }

  .mark::before {
    position: absolute;
    top: -8px;
    left: 50%;
    width: 1px;
    height: 6px;
    background: var(--color-border-strong);
    content: '';
  }

  .minor::before {
    height: 3px;
  }

  .clip::before {
    background: var(--color-warning-default);
  }
</style>
