<script lang="ts">
  import { tick } from 'svelte';
  import { Send, Smile } from '@lucide/svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Platform } from '$src/shared/bindings/Platform';
  import PlatformLogo from '../streaming/PlatformLogo.svelte';
  import { platformNames } from '../streaming/platforms';
  import EmojiPicker from './EmojiPicker.svelte';

  interface Props {
    limit: number;
    targets: Platform[];
    onsend: (text: string) => void;
  }

  let { limit, targets, onsend }: Props = $props();
  const closed = $derived(targets.length === 0);
  const sendsTo = $derived(
    t('chat.sendsTo', { names: targets.map((p) => platformNames[p]).join(', ') }),
  );
  let text = $state('');
  let picking = $state(false);
  let input = $state<HTMLTextAreaElement>();

  // Chats take one line: pasted line breaks become spaces.
  const oneLine = (value: string) => value.replace(/\r?\n/g, ' ');

  $effect(() => {
    void text;
    if (!input) return;
    input.style.height = 'auto';
    input.style.height = `${input.scrollHeight}px`;
  });

  function submit(event?: Event) {
    event?.preventDefault();
    const message = text.trim();
    if (!message || closed) return;
    picking = false;
    text = '';
    onsend(message);
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === 'Enter' && !event.isComposing) submit(event);
  }

  async function pick(emoji: string) {
    picking = false;
    const start = input?.selectionStart ?? text.length;
    const end = input?.selectionEnd ?? text.length;
    const next = `${text.slice(0, start)}${emoji}${text.slice(end)}`;
    if (next.length > limit) return;
    text = next;
    await tick();
    const caret = start + emoji.length;
    input?.focus();
    input?.setSelectionRange(caret, caret);
  }
</script>

{#if picking}
  <EmojiPicker onpick={pick} />
{/if}
<form class="compose" onsubmit={submit}>
  <div class="box">
    <span class="targets" role="img" aria-label={sendsTo} title={sendsTo}>
      {#each targets as platform (platform)}
        <PlatformLogo {platform} size={12} />
      {/each}
    </span>
    <textarea
      bind:this={input}
      bind:value={() => text, (value) => (text = oneLine(value))}
      rows="1"
      disabled={closed}
      maxlength={limit}
      aria-label={t('chat.message')}
      placeholder={t('chat.message')}
      onkeydown={keydown}></textarea>
    <span class="actions">
      {#if text}
        <span class="count">{limit - text.length}</span>
      {/if}
      <IconButton
        icon={Smile}
        label={t('chat.emojis')}
        disabled={closed}
        onclick={() => (picking = !picking)}
      />
      <IconButton icon={Send} label={t('chat.send')} disabled={closed || !text.trim()} submit />
    </span>
  </div>
</form>

<style>
  .compose {
    padding: var(--space-md) var(--space-lg);
    border-top: 1px solid var(--color-border-subtle);
  }

  .box {
    display: flex;
    align-items: flex-end;
    gap: var(--space-xs);
    padding: var(--space-xs) var(--space-xs) var(--space-xs) var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .box:focus-within {
    border-color: var(--color-accent-default);
  }

  textarea {
    flex: 1;
    min-width: 0;
    max-height: calc(5 * 20px + 12px);
    padding: 6px 0;
    border: none;
    outline: none;
    background: none;
    color: var(--color-text-primary);
    font: var(--text-body);
    line-height: 20px;
    resize: none;
    overflow-y: auto;
  }

  textarea:disabled {
    cursor: not-allowed;
  }

  .box:has(textarea:disabled) {
    opacity: 0.5;
  }

  textarea::placeholder {
    color: var(--color-text-tertiary);
  }

  .targets {
    display: flex;
    align-self: center;
    gap: 4px;
    margin-right: var(--space-xs);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  .count {
    color: var(--color-text-tertiary);
    font: var(--text-label);
    font-variant-numeric: tabular-nums;
  }
</style>
