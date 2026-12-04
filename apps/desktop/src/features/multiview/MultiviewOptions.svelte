<script lang="ts">
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MultiviewPrefs } from '$src/shared/bindings/MultiviewPrefs';
  import { saveMultiview } from './saveMultiview';

  interface Props {
    options: MultiviewPrefs;
  }

  let { options }: Props = $props();
  const toggles = [
    { key: 'clickToSwitch', label: 'multiview.clickToSwitch' },
    { key: 'labels', label: 'multiview.labels' },
    { key: 'safeArea', label: 'multiview.safeArea' },
  ] as const;
</script>

<div class="options" role="group" aria-label={t('multiview.options')}>
  <h3>{t('multiview.title')}</h3>
  {#each toggles as toggle (toggle.key)}
    <div class="row">
      <span>{t(toggle.label)}</span>
      <Toggle
        checked={options[toggle.key]}
        label={t(toggle.label)}
        onchange={(checked) => saveMultiview({ [toggle.key]: checked })}
      />
    </div>
  {/each}
</div>

<style>
  .options {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    width: 440px;
    padding: var(--space-lg);
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-lg);
    background: var(--color-bg-overlay);
    box-shadow: var(--shadow-popover);
  }

  h3 {
    margin: 0;
    font: var(--text-body-strong);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }
</style>
