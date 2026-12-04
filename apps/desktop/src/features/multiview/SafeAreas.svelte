<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import { SAFE_AREA } from './SAFE_AREA';

  const pct = (fraction: number) => `${fraction * PERCENT}%`;
  const { action, graphics, fourByThree, mark } = SAFE_AREA;
</script>

<div class="areas" aria-hidden="true">
  <span class="box" style:inset={pct(action)}></span>
  <span class="box" style:inset={pct(graphics)}></span>
  <span class="box" style:inset="{pct(graphics)} {pct(fourByThree)}"></span>
  <span class="mark horizontal" style:left="0" style:width={pct(mark)}></span>
  <span class="mark vertical" style:top="0" style:height={pct(mark)}></span>
  <span class="mark horizontal" style:right="0" style:width={pct(mark)}></span>
</div>

<style>
  .areas {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  span {
    position: absolute;
  }

  .box {
    border: 1px solid var(--color-text-primary);
  }

  .horizontal {
    top: 50%;
    border-top: 1px solid var(--color-text-primary);
  }

  .vertical {
    left: 50%;
    border-left: 1px solid var(--color-text-primary);
  }
</style>
