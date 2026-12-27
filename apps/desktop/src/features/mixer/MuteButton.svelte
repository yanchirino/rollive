<script lang="ts">
  import { Volume2, VolumeX } from '@lucide/svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import { t } from '$src/shared/i18n/translator.svelte';
  import MixerButton from './MixerButton.svelte';

  interface Props {
    muted: boolean;
    placement?: TooltipPlacement;
    onchange: (muted: boolean) => void;
  }

  let { muted, placement = TooltipPlacement.Left, onchange }: Props = $props();
</script>

<MixerButton
  icon={muted ? VolumeX : Volume2}
  label={t('mixer.mute')}
  pressed={muted}
  tone="live"
  {placement}
  onclick={() => onchange(!muted)}
/>
