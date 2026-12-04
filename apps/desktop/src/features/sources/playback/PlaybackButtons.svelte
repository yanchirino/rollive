<script lang="ts">
  import { Pause, Play, RotateCcw, SkipBack, SkipForward, Square } from '@lucide/svelte';
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MediaStatus } from '$src/shared/bindings/MediaStatus';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import type { PlayableKind } from './PlayableKind';

  interface Props {
    status: MediaStatus;
    kind: PlayableKind;
    compact?: boolean;
  }

  let { status, kind, compact = false }: Props = $props();

  interface Control {
    id: string;
    icon: LucideIcon;
    label: string;
    primary?: boolean;
    run: () => Promise<null>;
  }

  const source = $derived(status.source);
  const playing = $derived(status.state === 'playing');
  const restart: Control = $derived({
    id: 'restart',
    icon: RotateCcw,
    label: t('hotkeys.mediaRestart'),
    run: () => call(Command.MediaRestart, { source }),
  });
  const previous: Control = $derived({
    id: 'previous',
    icon: SkipBack,
    label: t('hotkeys.slidePrevious'),
    run: () => call(Command.MediaPrevious, { source }),
  });
  const playPause: Control = $derived({
    id: 'playPause',
    icon: playing ? Pause : Play,
    label: t(playing ? 'hotkeys.mediaPause' : 'hotkeys.mediaPlay'),
    primary: true,
    run: () => call(Command.MediaPlayPause, { source, pause: playing }),
  });
  const next: Control = $derived({
    id: 'next',
    icon: SkipForward,
    label: t('hotkeys.slideNext'),
    run: () => call(Command.MediaNext, { source }),
  });
  const stop: Control = $derived({
    id: 'stop',
    icon: Square,
    label: t('hotkeys.mediaStop'),
    run: () => call(Command.MediaStop, { source }),
  });
  const controls = $derived(
    kind === 'slideshow' ? [restart, previous, playPause, next, stop] : [restart, playPause, stop],
  );
</script>

<div class="buttons" class:compact>
  {#each controls as control (control.id)}
    <Tooltip text={control.label}>
      <button
        class:primary={control.primary}
        aria-label={control.label}
        onclick={() => void control.run()}
      >
        <Icon icon={control.icon} size={14} />
      </button>
    </Tooltip>
  {/each}
</div>

<style>
  .buttons {
    display: flex;
    gap: var(--space-sm);
  }

  button {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  button:hover {
    color: var(--color-text-primary);
  }

  .primary {
    border-color: var(--color-accent-default);
    background: var(--color-accent-default);
    color: var(--color-text-on-accent);
  }

  .primary:hover {
    background: var(--color-accent-hover);
    color: var(--color-text-on-accent);
  }

  .compact {
    gap: var(--space-xs);
  }

  .compact button {
    width: 24px;
    height: 24px;
    border: none;
    background: none;
    color: var(--color-text-tertiary);
  }

  .compact button:hover {
    color: var(--color-text-primary);
  }
</style>
