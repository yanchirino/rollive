<script lang="ts">
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SlideMode } from '$src/shared/bindings/SlideMode';
  import type { SlidePlayback } from '$src/shared/bindings/SlidePlayback';
  import type { SlideTransition } from '$src/shared/bindings/SlideTransition';
  import type { SlideshowBehavior } from '$src/shared/bindings/SlideshowBehavior';
  import type { SlideshowSettings } from '$src/shared/bindings/SlideshowSettings';
  import { CONTENT_SOURCE_RANGES } from './CONTENT_SOURCE_RANGES';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import SlideFileList from './SlideFileList.svelte';
  import { RESOLUTIONS } from '../../settings/video/resolutions';

  interface Props {
    slideshow: SlideshowSettings;
  }

  let { slideshow = $bindable() }: Props = $props();
  const SIZE_SEPARATOR = '×';

  const behaviors: readonly { value: SlideshowBehavior; label: string }[] = $derived([
    { value: 'alwaysPlay', label: t('slideshow.behavior.alwaysPlay') },
    { value: 'stopRestart', label: t('slideshow.behavior.stopRestart') },
    { value: 'pauseUnpause', label: t('slideshow.behavior.pauseUnpause') },
  ]);
  const modes: readonly { value: SlideMode; label: string }[] = $derived([
    { value: 'auto', label: t('slideshow.mode.auto') },
    { value: 'manual', label: t('slideshow.mode.manual') },
  ]);
  const transitions: readonly { value: SlideTransition; label: string }[] = $derived([
    { value: 'cut', label: t('slideshow.transition.cut') },
    { value: 'fade', label: t('slideshow.transition.fade') },
    { value: 'swipe', label: t('slideshow.transition.swipe') },
    { value: 'slide', label: t('slideshow.transition.slide') },
  ]);
  const playbacks: readonly { value: SlidePlayback; label: string }[] = $derived([
    { value: 'loop', label: t('slideshow.playback.loop') },
    { value: 'once', label: t('slideshow.playback.once') },
    { value: 'random', label: t('slideshow.playback.random') },
  ]);

  const sizeKey = (width: number, height: number) => `${width}${SIZE_SEPARATOR}${height}`;
  const sizes = $derived.by(() => {
    const listed = RESOLUTIONS.map((s) => sizeKey(s.width, s.height));
    const saved = sizeKey(slideshow.width, slideshow.height);
    return (listed.includes(saved) ? listed : [saved, ...listed]).map((value) => ({
      value,
      label: value,
    }));
  });

  function setSize(value: string) {
    const [width, height] = value.split(SIZE_SEPARATOR).map(Number);
    if (width && height) Object.assign(slideshow, { width, height });
  }
</script>

<SlideFileList bind:files={slideshow.files} />
<FormRow label={t('slideshow.behavior')}>
  <Select bind:value={slideshow.behavior} label={t('slideshow.behavior')} options={behaviors} />
</FormRow>
<FormRow label={t('slideshow.mode')}>
  <Segmented bind:value={slideshow.mode} label={t('slideshow.mode')} options={modes} />
</FormRow>
<FormRow label={t('slideshow.transition')}>
  <Select
    bind:value={slideshow.transition}
    label={t('slideshow.transition')}
    options={transitions}
  />
</FormRow>
<FormRow label={t('slideshow.transitionMs')}>
  <NumberField
    bind:value={slideshow.transitionMs}
    label={t('slideshow.transitionMs')}
    suffix={t('units.ms')}
    {...CONTENT_SOURCE_RANGES.transitionMs}
  />
</FormRow>
<FormRow label={t('slideshow.slideTimeMs')}>
  <NumberField
    bind:value={slideshow.slideTimeMs}
    label={t('slideshow.slideTimeMs')}
    suffix={t('units.ms')}
    {...CONTENT_SOURCE_RANGES.slideTimeMs}
  />
</FormRow>
<FormRow label={t('slideshow.playback')}>
  <Segmented bind:value={slideshow.playback} label={t('slideshow.playback')} options={playbacks} />
</FormRow>
<FormRow label={t('slideshow.hideWhenDone')}>
  <Toggle bind:checked={slideshow.hideWhenDone} label={t('slideshow.hideWhenDone')} />
</FormRow>
<FormRow label={t('slideshow.size')}>
  <Select
    value={sizeKey(slideshow.width, slideshow.height)}
    label={t('slideshow.size')}
    options={sizes}
    onchange={setSize}
  />
</FormRow>
