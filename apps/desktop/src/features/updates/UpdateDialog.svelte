<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import Button from '$src/shared/ui/Button.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { megabytes, percentOf } from './progressText';
  import type { UpdateInfo } from '$src/shared/bindings/UpdateInfo';
  import { cancelUpdate, dismissUpdate, installUpdate, updates } from './updateStore.svelte';

  interface Props {
    offer: UpdateInfo;
  }

  const WIDTH = 488;

  let { offer }: Props = $props();
  const progress = $derived(updates.progress);
  const percent = $derived(progress ? percentOf(progress) : 0);

  function close() {
    if (progress) void cancelUpdate();
    dismissUpdate();
  }
</script>

{#snippet footer()}
  {#if progress}
    <Button onclick={() => void cancelUpdate()}>{t('common.cancel')}</Button>
    <Button variant="primary" disabled>{t('updates.install')}</Button>
  {:else}
    <Button onclick={dismissUpdate}>{t('updates.later')}</Button>
    <Button variant="primary" onclick={() => void installUpdate()}>{t('updates.install')}</Button>
  {/if}
{/snippet}

<Window title={t('updates.available')} width={WIDTH} compact onclose={close} {footer}>
  <div class="body">
    <h2 class="name">{t('updates.release', { version: offer.version })}</h2>
    <span class="versions">{offer.currentVersion} → {offer.version}</span>
    {#if progress}
      <div class="download">
        <span class="row">
          <span>{t('updates.downloading')}</span>
          <span class="mono">{percent} %</span>
        </span>
        <div
          class="track"
          role="progressbar"
          aria-label={t('updates.downloading')}
          aria-valuemin={0}
          aria-valuemax={PERCENT}
          aria-valuenow={percent}
        >
          <span class="fill" style:width="{percent}%"></span>
        </div>
        <span class="size mono">{megabytes(progress)}</span>
      </div>
    {:else}
      {#if updates.error}<p class="error" role="alert">{t('updates.failed')}</p>{/if}
      {#if offer.notes.length > 0}
        <h3 class="caption">{t('updates.notes')}</h3>
        <ul class="notes">
          {#each offer.notes as note, index (index)}<li>{note}</li>{/each}
        </ul>
      {/if}
    {/if}
  </div>
</Window>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    padding: var(--space-xl);
  }

  .name {
    margin: 0;
    font: var(--text-heading);
  }

  .versions,
  .size {
    color: var(--color-text-tertiary);
  }

  .mono,
  .versions {
    font: var(--text-mono);
  }

  .caption {
    margin: var(--space-lg) 0 var(--space-xs);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .notes {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    margin: 0;
    padding-left: var(--space-lg);
    color: var(--color-text-secondary);
    font: var(--text-body);
  }

  .download {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    margin-top: var(--space-xl);
  }

  .row {
    display: flex;
    justify-content: space-between;
    font: var(--text-body-strong);
  }

  .track {
    height: 4px;
    border-radius: var(--radius-sm);
    background: var(--color-bg-overlay);
  }

  .fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--color-accent-default);
  }

  .size {
    align-self: flex-end;
  }

  .error {
    margin: var(--space-sm) 0 0;
    color: var(--color-live-default);
    font: var(--text-body);
  }
</style>
