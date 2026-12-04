<script lang="ts">
  import type { LinkState } from '$src/shared/bindings/LinkState';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { linkTone } from './linkTone';

  interface Props {
    state: LinkState;
  }

  let { state }: Props = $props();
  const tone = $derived(linkTone[state]);
</script>

<span class="link {tone.tone}"><span class="dot"></span>{t(tone.label)}</span>

<style>
  .link {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: var(--text-caption);
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentcolor;
  }

  .success {
    color: var(--color-success-default);
  }

  .warning {
    color: var(--color-warning-default);
  }

  .danger {
    color: var(--color-live-default);
  }

  .muted {
    color: var(--color-text-tertiary);
  }
</style>
