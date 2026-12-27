<script lang="ts">
  import { MonitorX } from '@lucide/svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { t } from '$src/shared/i18n/translator.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { screenAccess } from './screenDenied.svelte';

  const SETTINGS = 'x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture';
</script>

{#if screenAccess.denied}
  <Tooltip text={t('capture.screenDeniedHint')}>
    <Button variant="live" onclick={() => void openUrl(SETTINGS)}>
      <Icon icon={MonitorX} />{t('capture.screenDenied')}
    </Button>
  </Tooltip>
{/if}
