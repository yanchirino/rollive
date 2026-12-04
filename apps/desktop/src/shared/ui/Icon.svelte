<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';

  interface Props {
    icon: LucideIcon;
    size?: number;
  }

  let { icon: Glyph, size = 16 }: Props = $props();
</script>

<Glyph {size} strokeWidth={1.5} aria-hidden="true" />
