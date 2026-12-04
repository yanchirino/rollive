<script lang="ts">
  import { programScene } from '../scenes/programScene';
  import { Settings2, SlidersHorizontal } from '@lucide/svelte';
  import Dock from '$src/shared/ui/Dock.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import Channel from './Channel.svelte';
  import { DEFAULT_SOURCE_AUDIO } from './DEFAULT_SOURCE_AUDIO';
  import { hasAudio } from './hasAudio';
  import { hasVideo } from '../sources/properties/hasVideo';
  import { sourceMenuItems } from '../sources/sourceMenuItems';
  import { View } from '../studio/View';
  import { openView } from '../studio/studioStore.svelte';

  interface Props {
    setup: Setup;
  }

  let { setup }: Props = $props();

  // The mixer follows the program scene, like the output it controls.
  const programItems = $derived(programScene(setup.scenes)?.items ?? []);
  const channels = $derived(
    programItems.flatMap((item) => {
      const source = setup.scenes.sources.find((s) => s.id === item.source);
      return source && hasAudio(source.kind, source.id) ? [{ source, item: item.id }] : [];
    }),
  );
</script>

<Dock
  title={t('mixer.title')}
  icon={SlidersHorizontal}
  actionIcon={Settings2}
  actionLabel={t('audio.title')}
  onaction={() => openView(View.AdvancedAudio)}
>
  {#each channels as { source, item } (item)}
    <Channel
      {source}
      audio={setup.audio.sources[source.id] ?? DEFAULT_SOURCE_AUDIO}
      menu={sourceMenuItems(setup.scenes.program, item, programItems, hasVideo(source.kind))}
    />
  {/each}
</Dock>
