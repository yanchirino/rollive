<script lang="ts">
  import type { ChatEntry } from './ChatEntry';

  interface Props {
    entry: ChatEntry;
    first: boolean;
    author: string;
    locale: string;
  }

  let { entry, first, author, locale }: Props = $props();
  let time = $derived(new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit' }));
</script>

<li class="row" class:mine={entry.mine} class:first>
  <div class="bubble" class:host={entry.author === null}>
    {#if first && !entry.mine}<span class="author">{author}</span>{/if}
    <span class="text">{entry.text}</span>
    <time class="time">{time.format(entry.at)}</time>
  </div>
</li>

<style>
  .row {
    display: flex;
    margin-top: var(--space-xs);
  }

  .first {
    margin-top: var(--space-md);
  }

  .mine {
    justify-content: flex-end;
  }

  .bubble {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    column-gap: var(--space-md);
    max-width: 80%;
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-lg);
    background: var(--color-bg-overlay);
    overflow-wrap: anywhere;
  }

  .first .bubble {
    border-top-left-radius: 2px;
  }

  .mine .bubble {
    background: var(--color-accent-subtle);
  }

  .mine.first .bubble {
    border-top-left-radius: var(--radius-lg);
    border-top-right-radius: 2px;
  }

  .author {
    flex-basis: 100%;
    color: var(--color-warning-default);
    font: var(--text-label);
  }

  .host .author {
    color: var(--color-accent-default);
  }

  .time {
    margin-left: auto;
    color: var(--color-text-tertiary);
    font: var(--text-small);
  }

  .mine .time {
    color: var(--color-text-secondary);
  }
</style>
