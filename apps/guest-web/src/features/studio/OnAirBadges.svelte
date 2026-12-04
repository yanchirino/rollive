<script lang="ts">
  import { t } from '$src/shared/i18n/translator';
  import { onAir } from '../session/onAir.svelte';
</script>

{#if onAir.live || onAir.recording}
  <div class="badges">
    {#if onAir.live}<span class="badge live">{t('onAir.live')}</span>{/if}
    {#if onAir.recording}<span class="badge">{t('onAir.recording')}</span>{/if}
  </div>
{/if}

<style>
  .badges {
    position: absolute;
    top: var(--space-lg);
    left: var(--space-lg);
    display: flex;
    gap: var(--space-sm);
  }

  .badge {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 28px;
    padding: 0 var(--space-lg) 0 var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-full);
    background: var(--color-bg-canvas);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .badge::before {
    width: 8px;
    height: 8px;
    border-radius: var(--radius-full);
    background: var(--color-live-default);
    content: '';
  }

  .live {
    border-color: var(--color-live-default);
    background: var(--color-live-default);
    color: var(--color-text-on-danger);
  }

  .live::before {
    background: var(--color-text-on-danger);
  }
</style>
