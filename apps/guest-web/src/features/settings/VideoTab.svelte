<script lang="ts">
  import { t } from '$src/shared/i18n/translator';
  import Video from '$src/shared/ui/Video.svelte';
  import { DeviceKind } from '../devices/DeviceKind';
  import DeviceSelect from '../devices/DeviceSelect.svelte';
  import { devices } from '../devices/devices.svelte';
</script>

<div class="tab">
  <p class="label">{t('devices.camera')}</p>
  <DeviceSelect kind={DeviceKind.Camera} />
  <div class="preview">
    <Video stream={devices.local} label={t('devices.camera')} muted mirror />
  </div>
</div>

<style>
  .tab {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
  }

  .label {
    margin: 0;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .preview {
    aspect-ratio: 16 / 9;
    overflow: hidden;
    border-radius: var(--radius-lg);
  }
</style>
