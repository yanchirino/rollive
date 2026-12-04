<script lang="ts">
  import { Video, VideoOff } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator';
  import Icon from '$ui/Icon.svelte';
  import { devices, hasCamera, toggleCam } from './devices.svelte';

  let label = $derived(t(devices.camOn ? 'controls.camOff' : 'controls.camOn'));
</script>

<button
  class="round"
  class:off={!devices.camOn}
  aria-label={label}
  title={label}
  disabled={!hasCamera()}
  onclick={toggleCam}
>
  <Icon icon={devices.camOn ? Video : VideoOff} size={20} />
</button>
