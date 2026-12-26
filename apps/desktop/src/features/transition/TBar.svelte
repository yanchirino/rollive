<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { TBAR_STEPS } from './TBAR';
  import { tbarResets } from './tbarResets';
  import { moveTbar, releaseTbar } from './transitionCommands';

  interface Props {
    /** Whether a scene is cued in preview, ready to be taken. */
    cued: boolean;
  }

  let { cued }: Props = $props();
  let position = $state(0);

  async function release() {
    const released = position;
    if (tbarResets(released)) position = 0;
    await releaseTbar(released);
  }
</script>

<span class="slot">
  <Tooltip text={t('transition.tbar')} hint={t('transition.tbarHint')}>
    <input
      class="tbar"
      type="range"
      min={0}
      max={TBAR_STEPS}
      step={1}
      aria-label={t('transition.tbar')}
      aria-orientation="vertical"
      aria-valuetext={`${Math.round((position / TBAR_STEPS) * PERCENT)} ${t('units.percent')}`}
      disabled={!cued && position === 0}
      bind:value={position}
      oninput={() => moveTbar(position)}
      onchange={release}
    />
  </Tooltip>
</span>

<style>
  .slot {
    display: flex;
    flex: none;
    margin-top: var(--caption-height);
  }

  .tbar {
    width: 28px;
    height: var(--tbar-length, 60cqh);
    margin: 0;
    appearance: none;
    background: linear-gradient(var(--color-border-subtle) 0 0) center / 4px 100% no-repeat;
    writing-mode: vertical-lr;
    cursor: ns-resize;
  }

  .tbar::-webkit-slider-thumb {
    width: 28px;
    height: 14px;
    border: 1px solid var(--color-border-strong);
    border-radius: 4px;
    appearance: none;
    background: var(--color-border-default);
  }

  .tbar:disabled {
    cursor: default;
    opacity: 0.4;
  }
</style>
