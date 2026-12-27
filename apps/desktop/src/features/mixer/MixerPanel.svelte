<script lang="ts">
  import { programScene } from '../scenes/programScene';
  import { Settings2, SlidersHorizontal } from '@lucide/svelte';
  import Dock from '$src/shared/ui/Dock.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import Channel from './Channel.svelte';
  import { DEFAULT_SOURCE_AUDIO } from './DEFAULT_SOURCE_AUDIO';
  import { mixerSources } from './mixerSources';
  import { hasVideo } from '../sources/properties/hasVideo';
  import { sourceMenuItems } from '../sources/sourceMenuItems';
  import { View } from '../studio/View';
  import { openView } from '../studio/studioStore.svelte';

  interface Props {
    setup: Setup;
  }

  let { setup }: Props = $props();
  const channels = $derived(mixerSources(setup));
  const programItems = $derived(programScene(setup.scenes)?.items ?? []);
</script>

<Dock
  title={t('mixer.title')}
  detail={t('mixer.sampleRate')}
  icon={SlidersHorizontal}
  actionIcon={Settings2}
  actionLabel={t('mixer.windowTitle')}
  onaction={() => openView(View.Mixer)}
  placeholder={channels.length === 0 ? t('mixer.empty') : undefined}
>
  {#each channels as { source, item } (item)}
    <Channel
      {source}
      audio={setup.audio.sources[source.id] ?? DEFAULT_SOURCE_AUDIO}
      menu={sourceMenuItems(setup.scenes.program, item, programItems, hasVideo(source.kind))}
    />
  {/each}
</Dock>
