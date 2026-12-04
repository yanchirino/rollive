<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import { frameRate } from '../settings/video/frameRate';
  import { Check } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { formatNumber } from '$src/shared/format/formatNumber';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { prefs } from '../settings/prefs/prefsStore.svelte';
  import { setups } from '../setups/setupStore.svelte';
  import { resolution } from '../setups/resolution';
  import PlatformLogo from '../streaming/PlatformLogo.svelte';
  import type { Recommendation } from '$src/shared/bindings/Recommendation';
  import { WizardStep } from './WizardStep';
  import { WizardUsage } from './WizardUsage';
  import { FRAME_RATES } from './FRAME_RATES';
  import { HEIGHTS } from './HEIGHTS';
  import { stepLabels } from './stepLabels';
  import { usageLabels } from './usageLabels';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  const steps = Object.values(WizardStep);
  let step = $state<WizardStep>(WizardStep.Usage);
  // svelte-ignore state_referenced_locally
  let usage = $state<WizardUsage>(setup.kind === 'stream' ? WizardUsage.Both : WizardUsage.Record);
  // svelte-ignore state_referenced_locally
  let height = $state(String(setup.video.outputHeight));
  // svelte-ignore state_referenced_locally
  let fps = $state(String(Math.round(frameRate(setup.video.frameRate))));
  let result = $state<Recommendation | null>(null);
  let failed = $state(false);

  const usageOptions = Object.values(WizardUsage).map((value) => ({
    value,
    label: t(usageLabels[value]),
  }));
  const heightOptions = HEIGHTS.map((h) => ({ value: String(h), label: `${h}${t('units.p')}` }));
  const fpsOptions = FRAME_RATES.map((f) => ({
    value: String(f),
    label: `${f} ${t('units.fps')}`,
  }));
  const kbps = (value: number) => t('stats.kbps', { value: formatNumber(value) });
  const maxUpload = $derived(Math.max(1, ...(result?.probes.map((p) => p.uploadKbps) ?? [])));

  async function test() {
    step = WizardStep.Test;
    failed = false;
    try {
      result = await call(Command.RunWizard, {
        request: { usage, maxHeight: Number(height), fps: Number(fps) },
      });
      step = WizardStep.Result;
    } catch {
      failed = true;
    }
  }

  function back() {
    step = step === WizardStep.Result ? WizardStep.Video : WizardStep.Usage;
  }

  async function applyResult() {
    if (!result) return;
    setups.active = await call(Command.ApplyRecommendation, { recommendation: result });
    onclose();
  }
</script>

{#snippet footer()}
  {#if step !== WizardStep.Usage && step !== WizardStep.Test}
    <Button onclick={back}>{t('wizard.back')}</Button>
  {/if}
  <span class="spacer"></span>
  <Button onclick={onclose}>{t('common.cancel')}</Button>
  {#if step === WizardStep.Usage}
    <Button variant="primary" onclick={() => (step = WizardStep.Video)}>{t('wizard.next')}</Button>
  {:else if step === WizardStep.Video || failed}
    <Button variant="primary" onclick={test}>{t('wizard.test')}</Button>
  {:else if step === WizardStep.Result}
    <Button variant="primary" onclick={applyResult}>
      <Icon icon={Check} />{t('wizard.apply')}
    </Button>
  {/if}
{/snippet}

<Window title={t('wizard.title')} width={920} {onclose} {footer}>
  <ol class="steps">
    {#each steps as item (item)}
      <li class:done={item < step} class:current={item === step}>
        <span class="badge">
          {#if item < step}<Icon icon={Check} size={12} />{:else}{item + 1}{/if}
        </span>
        {t(stepLabels[item])}
      </li>
    {/each}
  </ol>
  <div class="body">
    {#if step === WizardStep.Usage}
      <Segmented options={usageOptions} bind:value={usage} label={t('wizard.step.usage')} accent />
    {:else if step === WizardStep.Video}
      <div class="row">
        <span>{t('wizard.resolution')}</span>
        <Segmented options={heightOptions} bind:value={height} label={t('wizard.resolution')} />
      </div>
      <div class="row">
        <span>{t('wizard.fps')}</span>
        <Segmented options={fpsOptions} bind:value={fps} label={t('wizard.fps')} />
      </div>
    {:else if step === WizardStep.Test}
      <p class="status" role="status">{failed ? t('wizard.failed') : t('wizard.testing')}</p>
    {:else if result}
      <div class="result">
        <dl class="table">
          <dt>{t('wizard.base')}</dt>
          <dd>{resolution(setup.video.baseWidth, setup.video.baseHeight)}</dd>
          <dt>{t('wizard.output')}</dt>
          <dd>{resolution(result.outputWidth, result.outputHeight)}</dd>
          <dt>{t('wizard.fps')}</dt>
          <dd>{result.fps}</dd>
          <dt>{t('wizard.encoder')}</dt>
          <dd>{t(result.hardwareEncoder ? 'wizard.hardware' : 'wizard.software')}</dd>
          {#if usage !== WizardUsage.Record}
            <dt>{t('wizard.streamBitrate')}</dt>
            <dd>{kbps(result.streamKbps)}</dd>
          {/if}
          {#if usage !== WizardUsage.Stream}
            <dt>{t('wizard.recordBitrate')}</dt>
            <dd>{kbps(result.recordKbps)}</dd>
          {/if}
        </dl>
        {#if result.probes.length > 0}
          <section class="network" aria-label={t('wizard.network')}>
            <h3>{t('wizard.network')}</h3>
            {#each result.probes as probe (probe.id)}
              {@const destination = prefs.value?.destinations.find((d) => d.id === probe.id)}
              {#if destination}
                <div class="probe">
                  <PlatformLogo platform={destination.platform} size={14} />
                  <span class="name">{destination.name}</span>
                  <span class="mono">
                    {probe.latencyMs === null ? '' : t('stats.ms', { value: probe.latencyMs })}
                  </span>
                  <span class="mono">{kbps(probe.uploadKbps)}</span>
                </div>
                <span class="bar" style:width="{(probe.uploadKbps / maxUpload) * PERCENT}%"></span>
              {/if}
            {/each}
          </section>
        {/if}
      </div>
    {/if}
  </div>
</Window>

<style>
  .steps {
    display: flex;
    gap: var(--space-xl);
    margin: 0;
    padding: var(--space-lg) var(--space-xl);
    border-bottom: 1px solid var(--color-border-subtle);
    list-style: none;
    color: var(--color-text-tertiary);
    font: var(--text-body-strong);
  }

  .steps li {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .steps .current,
  .steps .done {
    color: var(--color-text-primary);
  }

  .badge {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--color-bg-overlay);
    font: var(--text-caption);
  }

  .current .badge {
    background: var(--color-accent-default);
    color: var(--color-text-on-accent);
  }

  .done .badge {
    background: var(--color-success-subtle);
    color: var(--color-success-default);
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    padding: var(--space-xl);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font: var(--text-body);
  }

  .status {
    color: var(--color-text-secondary);
    font: var(--text-body);
  }

  .result {
    display: grid;
    grid-template-columns: 1.6fr 1fr;
    gap: var(--space-lg);
    align-items: start;
  }

  .table {
    display: grid;
    grid-template-columns: 1fr auto;
    margin: 0;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  dt,
  dd {
    margin: 0;
    padding: var(--space-md) 14px;
    border-bottom: 1px solid var(--color-border-subtle);
    font: var(--text-body);
  }

  dd {
    font: var(--text-mono);
    text-align: right;
  }

  .network {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .network h3 {
    margin: 0;
    font: var(--text-body-strong);
  }

  .probe {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .probe .name {
    flex: 1;
    font: var(--text-body);
  }

  .mono {
    color: var(--color-success-default);
    font: var(--text-mono-small);
  }

  .bar {
    height: 3px;
    border-radius: var(--radius-full);
    background: var(--color-success-default);
  }

  .spacer {
    flex: 1;
  }
</style>
