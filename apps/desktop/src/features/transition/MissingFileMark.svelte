<script lang="ts">
  import { TriangleAlert } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
</script>

<span
  class="mark"
  role="img"
  aria-label={t('transition.missingFile')}
  title={t('transition.missingFile')}
>
  <Icon icon={TriangleAlert} size={14} />
</span>

<style>
  .mark {
    display: flex;
    color: var(--color-live-default);
  }
</style>
