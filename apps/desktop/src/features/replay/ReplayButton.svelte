<script lang="ts">
  import { Check, History } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { replay, saveReplay } from './replayStore.svelte';

  interface Props {
    seconds: number;
  }

  let { seconds }: Props = $props();
</script>

<Tooltip text={t('replay.hint', { seconds })}>
  <Button variant="ghost" onclick={saveReplay}>
    {#if replay.saved}
      <Icon icon={Check} size={14} />{t('replay.saved')}
    {:else}
      <Icon icon={History} size={14} />{t('replay.save')}
    {/if}
  </Button>
</Tooltip>
