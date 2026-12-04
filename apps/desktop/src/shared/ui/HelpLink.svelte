<script lang="ts">
  import { ExternalLink } from '@lucide/svelte';
  import Icon from './Icon.svelte';

  interface Props {
    label: string;
    onclick: () => void;
  }

  let { label, onclick }: Props = $props();
</script>

<button class="link" {onclick}><Icon icon={ExternalLink} size={12} />{label}</button>

<style>
  .link {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: var(--space-xs);
    padding: 0;
    border: none;
    background: none;
    color: var(--color-accent-default);
    font: var(--text-label);
    cursor: pointer;
  }
</style>
