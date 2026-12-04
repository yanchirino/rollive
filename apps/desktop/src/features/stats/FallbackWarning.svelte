<script lang="ts">
  import { TriangleAlert } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
</script>

<Tooltip text={t('stats.fallback')}>
  <span class="warn" aria-label={t('stats.fallback')} role="img">
    <Icon icon={TriangleAlert} size={12} />
  </span>
</Tooltip>

<style>
  .warn {
    display: inline-flex;
    color: var(--color-warning-default);
  }
</style>
