<script lang="ts">
  interface Props {
    stream: MediaStream | null;
    label: string;
    muted?: boolean;
    mirror?: boolean;
    sinkId?: string;
    fit?: 'cover' | 'contain';
    element?: HTMLVideoElement | null;
  }

  let {
    stream,
    label,
    muted = false,
    mirror = false,
    sinkId = '',
    fit = 'cover',
    element = $bindable(null),
  }: Props = $props();

  $effect(() => {
    const node = element;
    if (!node) return;
    // The attribute alone does not mute a stream, and browsers refuse to autoplay unmuted media.
    node.muted = muted;
    node.srcObject = stream;
    void node.play().catch(() => undefined);
  });

  $effect(() => {
    const node = element;
    if (node && sinkId && 'setSinkId' in node) void node.setSinkId(sinkId).catch(() => undefined);
  });
</script>

<video
  bind:this={element}
  class="video"
  class:mirror
  style:object-fit={fit}
  aria-label={label}
  autoplay
  playsinline
  {muted}
></video>

<style>
  .video {
    display: block;
    width: 100%;
    height: 100%;
    background: var(--color-bg-overlay);
  }

  .mirror {
    transform: scaleX(-1);
  }
</style>
