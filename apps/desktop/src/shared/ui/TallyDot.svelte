<script lang="ts">
  import type { TallyTone } from './TallyTone';

  interface Props {
    tone: TallyTone;
    onAir?: boolean;
  }

  let { tone, onAir = false }: Props = $props();
</script>

<span class="dot {tone}" class:on-air={onAir}></span>

<style>
  .dot {
    flex-shrink: 0;
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .program {
    background: var(--color-program);
  }

  .preview {
    background: var(--color-preview);
  }

  .on-air {
    background: var(--color-live-default);
  }
</style>
