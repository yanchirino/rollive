<script lang="ts">
  import { Download } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { updates } from './updateStore.svelte';
</script>

{#if updates.ready}
  <Tooltip text={t('updates.release', { version: updates.ready.version })}>
    <Button variant="accent-subtle" onclick={() => (updates.confirming = true)}>
      <Icon icon={Download} />{t('updates.update')}
    </Button>
  </Tooltip>
{/if}
