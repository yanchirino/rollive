<script lang="ts">
  import { VolumeX } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { DEFAULT_SOURCE_AUDIO } from '../DEFAULT_SOURCE_AUDIO';
  import { mixerSources } from '../mixerSources';
  import MixerStrip from './MixerStrip.svelte';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  const WIDTH = 1160;
</script>

<Window title={t('mixer.windowTitle')} width={WIDTH} {onclose}>
  <div class="strips">
    {#each mixerSources(setup) as { source, item } (item)}
      <MixerStrip {source} audio={setup.audio.sources[source.id] ?? DEFAULT_SOURCE_AUDIO} />
    {:else}
      <p><Icon icon={VolumeX} size={18} />{t('mixer.empty')}</p>
    {/each}
  </div>
  {#snippet footer()}
    <Button onclick={onclose}>{t('common.close')}</Button>
  {/snippet}
</Window>

<style>
  .strips {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    padding: var(--space-xl);
  }

  p {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    color: var(--color-text-tertiary);
    font: var(--text-body);
  }
</style>
