<script lang="ts">
  import { Download } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { recording } from '../recording/recordingStore.svelte';
  import { streaming } from '../streaming/streamingStore.svelte';
  import { installUpdate, updates } from './updateStore.svelte';

  const onAir = $derived(streaming.active || recording.active);
</script>

{#if updates.ready}
  <Tooltip
    text={onAir ? t('updates.onAir') : t('updates.release', { version: updates.ready.version })}
  >
    <Button
      variant="accent-subtle"
      disabled={onAir || updates.installing}
      onclick={() => void installUpdate()}
    >
      <Icon icon={Download} />{t('updates.update')}
    </Button>
  </Tooltip>
{/if}
