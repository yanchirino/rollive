<script lang="ts">
  import type { ChatPart } from '$src/shared/bindings/ChatPart';

  interface Props {
    parts: ChatPart[];
  }

  let { parts }: Props = $props();
  let broken = $state<string[]>([]);
</script>

{#each parts as part, index (index)}
  {#if part.type === 'text'}{part.text}{:else if part.url && !broken.includes(part.url)}<img
      class="emote"
      src={part.url}
      alt={part.name}
      title={part.name}
      onerror={() => (broken = [...broken, part.url ?? ''])}
    />{:else}<span class="pill">{part.name}</span>{/if}
{/each}

<style>
  .emote {
    height: calc(22px * var(--chat-scale, 1));
    vertical-align: middle;
  }

  .pill {
    display: inline-block;
    padding: 0 var(--space-sm);
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
    font: var(--text-label);
    vertical-align: middle;
  }
</style>
