<script lang="ts">
  import { Film, Keyboard, Layers, Monitor, Radio, Users, Volume2 } from '@lucide/svelte';
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { Setup } from '$src/shared/bindings/Setup';
  import type { SetupSummary } from '$src/shared/bindings/SetupSummary';
  import { hasAudio } from '../mixer/hasAudio';
  import { bitrateOf } from '../settings/output/encoderBitrate';
  import { RECORDING_CONTAINERS } from '../settings/output/recordingContainers';
  import { frameRate } from '../settings/video/frameRate';
  import { resolution } from './resolution';
  import { isStreaming, supportsGuests } from './setupKinds';

  interface Props {
    setup: Setup;
    summary: SetupSummary;
  }

  interface Part {
    icon: LucideIcon;
    name: MessageKey;
    detail: string;
  }

  let { setup, summary }: Props = $props();

  const container = $derived(
    RECORDING_CONTAINERS.find((c) => c.value === setup.recording.container),
  );
  const parts = $derived<Part[]>([
    {
      icon: Layers,
      name: 'setups.part.scenes',
      detail: t('setups.part.scenes.detail', { scenes: summary.scenes, sources: summary.sources }),
    },
    {
      icon: Volume2,
      name: 'setups.part.audio',
      detail: t('setups.part.audio.detail', {
        sources: setup.scenes.sources.filter((s) => hasAudio(s.kind, s.id)).length,
        rate: t('mixer.sampleRate'),
      }),
    },
    {
      icon: Film,
      name: 'setups.part.recording',
      detail: container ? t(container.label) : '',
    },
    ...(isStreaming(setup.kind)
      ? [
          {
            icon: Radio,
            name: 'setups.part.stream' as const,
            detail: t('setups.part.stream.detail', {
              destinations: setup.destinations.length,
              kbps: bitrateOf(setup.stream.encoder),
            }),
          },
        ]
      : []),
    ...(supportsGuests(setup.kind)
      ? [
          {
            icon: Users,
            name: 'setups.part.guests' as const,
            detail: setup.guests.enabled
              ? t('setups.part.guests.detail', { max: setup.guests.slots.length })
              : t('setups.part.guests.disabled'),
          },
        ]
      : []),
    {
      icon: Monitor,
      name: 'setups.part.video',
      detail: t('setups.part.video.detail', {
        base: resolution(summary.video.baseWidth, summary.video.baseHeight),
        output: resolution(summary.video.outputWidth, summary.video.outputHeight),
        fps: frameRate(summary.video.frameRate),
      }),
    },
    {
      icon: Keyboard,
      name: 'setups.part.hotkeys',
      detail: t('setups.part.hotkeys.detail', {
        hotkeys: setup.hotkeys.filter((h) => h.bindings.length > 0).length,
      }),
    },
  ]);
</script>

<ul>
  {#each parts as part (part.name)}
    <li>
      <Icon icon={part.icon} />
      <span class="name">{t(part.name)}</span>
      <span class="detail">{part.detail}</span>
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 0;
    padding: 0;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-raised);
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 16px 170px 1fr;
    gap: var(--space-md);
    align-items: center;
    height: 52px;
    margin: 0 var(--space-lg);
    color: var(--color-accent-default);
  }

  li + li {
    border-top: 1px solid var(--color-border-subtle);
  }

  .name {
    color: var(--color-text-primary);
    font: var(--text-heading);
    font-size: 13px;
  }

  .detail {
    color: var(--color-text-secondary);
    font: 400 12px/1.3 var(--font-sans);
  }
</style>
