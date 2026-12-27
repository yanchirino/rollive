<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { releaseNotes, type NoteSpan } from './releaseNotes';

  let { markdown }: { markdown: string } = $props();
  /** The only site the app may open from release notes. */
  const GITHUB = 'https://github.com/';
  const lines = $derived(releaseNotes(markdown));
</script>

{#snippet text(spans: NoteSpan[])}
  {#each spans as span, n (n)}
    {#if span.url?.startsWith(GITHUB)}
      {@const url = span.url}
      <button class="link" onclick={() => void openUrl(url)}>{span.text}</button>
    {:else if span.strong}
      <strong>{span.text}</strong>
    {:else if span.code}
      <code>{span.text}</code>
    {:else}
      {span.text}
    {/if}
  {/each}
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="notes" role="region" aria-label={t('updates.notes')} tabindex="0">
  {#each lines as line, n (n)}
    {#if line.kind === 'heading'}
      <h4>{@render text(line.spans)}</h4>
    {:else}
      <p class={line.kind}>{@render text(line.spans)}</p>
    {/if}
  {:else}
    <p class="text">{t('updates.noNotes')}</p>
  {/each}
</div>

<style>
  .notes {
    max-height: 180px;
    padding: var(--space-md) 14px;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    color: var(--color-text-secondary);
    font: var(--text-body);
    line-height: 1.7;
    overflow: hidden auto;
    overflow-wrap: anywhere;
    user-select: text;
  }

  h4 {
    margin: 0 0 var(--space-xs);
    color: var(--color-text-primary);
    font: var(--text-heading);
    font-size: 13px;
  }

  :is(p, h4) + h4 {
    margin-top: var(--space-md);
  }

  p {
    margin: 0;
  }

  .item {
    position: relative;
    padding-left: 14px;
  }

  .item::before {
    content: '•';
    position: absolute;
    left: 0;
  }

  strong {
    color: var(--color-text-primary);
    font-weight: 600;
  }

  code {
    font: var(--text-mono-small);
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--color-accent-default);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .link:hover {
    text-decoration: underline;
  }
</style>
