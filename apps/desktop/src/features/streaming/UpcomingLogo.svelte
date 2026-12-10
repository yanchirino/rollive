<script lang="ts">
  import { upcomingLogos } from './upcomingLogos';
  import type { UpcomingPlatform } from './upcomingPlatforms';

  interface Props {
    platform: UpcomingPlatform;
    size?: number;
  }

  let { platform, size = 18 }: Props = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
  <path d={upcomingLogos[platform]} />
</svg>

<style>
  svg {
    fill: var(--color-text-tertiary);
  }
</style>
