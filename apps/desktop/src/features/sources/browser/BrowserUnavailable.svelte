<script lang="ts">
  import { Globe } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { browserAvailable } from './browserAvailable';

  let available = $state(true);

  $effect(() => {
    void browserAvailable().then((value) => (available = value));
  });
</script>

{#if !available}
  <p class="unavailable"><Icon icon={Globe} size={14} />{t('browser.unavailable')}</p>
{/if}

<style>
  .unavailable {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: 0;
    padding: var(--space-sm) var(--space-md);
    border: 1px solid var(--color-warning-default);
    border-radius: var(--radius-md);
    background: var(--color-warning-subtle);
    color: var(--color-warning-default);
    font: var(--text-label);
  }
</style>
