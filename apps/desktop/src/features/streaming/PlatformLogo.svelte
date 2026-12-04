<script lang="ts">
  import { Server } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import type { Platform } from '$src/shared/bindings/Platform';

  interface Props {
    platform: Platform;
    size?: number;
  }

  let { platform, size = 18 }: Props = $props();
</script>

{#if platform === 'twitch'}
  <svg class="twitch" width={size} height={size} viewBox="0 0 17.14 20" aria-hidden="true">
    <path
      d="M8.21 3.93h1.43v4.28H8.21zm3.93 0h1.43v4.28h-1.43zM3.57 0 0 3.57v12.86h4.28V20l3.58-3.57h2.85L17.14 10V0zm12.14 9.29-2.85 2.85H10l-2.5 2.5v-2.5H4.28V1.43h11.43z"
    />
  </svg>
{:else if platform === 'youtube'}
  <svg class="youtube" width={size} height={size} viewBox="0 0 20 14.1" aria-hidden="true">
    <path
      d="M19.58 2.2A2.5 2.5 0 0 0 17.81.43C16.25 0 10 0 10 0S3.75 0 2.19.43A2.5 2.5 0 0 0 .42 2.2C0 3.78 0 7.05 0 7.05s0 3.27.42 4.85a2.5 2.5 0 0 0 1.77 1.77C3.75 14.1 10 14.1 10 14.1s6.25 0 7.81-.43a2.5 2.5 0 0 0 1.77-1.77c.42-1.58.42-4.85.42-4.85s0-3.27-.42-4.85"
    />
    <path class="play" d="M8 10.02V4.08l5.23 2.97z" />
  </svg>
{:else if platform === 'kick'}
  <svg class="kick" width={size} height={size} viewBox="0 0 17.78 20" aria-hidden="true">
    <path
      d="M0 0h6.67v4.44h2.22V2.22h2.22V0h6.67v6.67h-2.22v2.22h-2.23v2.22h2.23v2.22h2.22V20h-6.67v-2.22H8.89v-2.22H6.67V20H0z"
    />
  </svg>
{:else}
  <Icon icon={Server} {size} />
{/if}

<style>
  .twitch {
    fill: var(--color-brand-twitch);
  }

  .youtube {
    fill: var(--color-brand-youtube);
  }

  .youtube .play {
    fill: var(--color-text-primary);
  }

  .kick {
    fill: var(--color-brand-kick);
  }
</style>
