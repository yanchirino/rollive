<script lang="ts">
  import { t } from '$src/shared/i18n/translator.svelte';
</script>

<span class="badge">{t('rec.slowDisk')}</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    height: 20px;
    padding: 0 var(--space-sm);
    border-radius: var(--radius-sm);
    background: var(--color-warning-subtle);
    color: var(--color-warning-default);
    font: var(--text-micro);
    white-space: nowrap;
  }
</style>
