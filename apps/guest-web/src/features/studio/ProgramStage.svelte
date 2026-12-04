<script lang="ts">
  import { MonitorPlay, VideoOff } from '@lucide/svelte';
  import Icon from '$ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator';
  import LoadingDots from '$src/shared/ui/LoadingDots.svelte';
  import Video from '$src/shared/ui/Video.svelte';
  import AudioBars from '../devices/AudioBars.svelte';
  import { devices } from '../devices/devices.svelte';
  import { session } from '../session/session.svelte';
  import { watchFrames } from './watchFrames';

  interface Props {
    element?: HTMLVideoElement | null;
  }

  let { element = $bindable(null) }: Props = $props();
  let ratio = $state(16 / 9);

  $effect(() => {
    const video = element;
    if (!video) return;
    const update = () => {
      if (video.videoWidth && video.videoHeight) ratio = video.videoWidth / video.videoHeight;
    };
    video.addEventListener('resize', update);
    return () => video.removeEventListener('resize', update);
  });

  let flowing = $state(true);
  $effect(() => {
    if (!element || !session.remoteVideo) return;
    flowing = true;
    return watchFrames(element, (next) => (flowing = next));
  });
</script>

<div class="program">
  {#if session.remote}
    <!-- Kept even without a picture: it is what plays the program's sound. -->
    <div class="feed" class:hidden={!session.remoteVideo || !flowing}>
      <!-- Sized to the picture so the pill sits on the image, not on the letterbox. -->
      <div class="frame" style:--ratio={ratio}>
        <Video
          bind:element
          stream={session.remote}
          label={t('program.label')}
          sinkId={devices.speakerId}
          fit="contain"
        />
        <span class="pill"><Icon icon={MonitorPlay} size={14} />{t('program.label')}</span>
      </div>
    </div>
    {#if !session.remoteVideo}
      <AudioBars stream={session.remote} />
    {:else if !flowing}
      <div class="cut">
        <span class="cut-icon"><Icon icon={VideoOff} size={28} /></span>
        {t('program.noVideo')}
      </div>
    {/if}
  {:else}
    <LoadingDots />
  {/if}
</div>

<style>
  .program {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    overflow: hidden;
    border-radius: var(--radius-xl);
    background: var(--color-bg-raised);
  }

  .feed {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    container-type: size;
  }

  .frame {
    position: relative;
    width: min(100cqw, 100cqh * var(--ratio));
    aspect-ratio: var(--ratio);
  }

  .pill {
    position: absolute;
    top: var(--space-lg);
    right: var(--space-lg);
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    height: 28px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-program);
    border-radius: var(--radius-full);
    background: color-mix(in srgb, var(--color-program-subtle) 85%, transparent);
    color: var(--color-program);
    font: var(--text-caption);
  }

  .cut {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .cut-icon {
    display: grid;
    place-items: center;
    width: 64px;
    height: 64px;
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
  }

  .hidden {
    visibility: hidden;
  }
</style>
