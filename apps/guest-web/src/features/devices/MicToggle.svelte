<script lang="ts">
  import { Mic, MicOff } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator';
  import Icon from '$ui/Icon.svelte';
  import { devices, toggleMic } from './devices.svelte';

  let label = $derived(t(devices.micOn ? 'controls.micOff' : 'controls.micOn'));
</script>

<button
  class="round"
  class:off={!devices.micOn}
  aria-label={label}
  title={label}
  onclick={toggleMic}
>
  <Icon icon={devices.micOn ? Mic : MicOff} size={20} />
</button>
