<script lang="ts">
  import { Clock, Link2, MessageSquare, Send, Trash2 } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Destination } from '$src/shared/bindings/Destination';
  import type { Platform } from '$src/shared/bindings/Platform';
  import PlatformLogo from '../streaming/PlatformLogo.svelte';
  import { platformNames } from '../streaming/platforms';
  import { chatPlatforms } from './chatPlatforms';
  import { chat, connectChat, deleteMessage, sendChat, timeoutAuthor } from './chatStore.svelte';

  interface Props {
    destinations: Destination[];
  }

  let { destinations }: Props = $props();
  let hidden = $state<Platform[]>([]);
  let text = $state('');

  const followed = $derived(chatPlatforms(destinations));
  const shown = $derived(followed.filter((p) => !hidden.includes(p)));
  const visible = $derived(chat.messages.filter((m) => shown.includes(m.platform)));
  const missing = $derived(shown.find((p) => !chat.accounts.includes(p)));

  function toggle(platform: Platform) {
    hidden = hidden.includes(platform)
      ? hidden.filter((p) => p !== platform)
      : [...hidden, platform];
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    const message = text.trim();
    if (!message) return;
    await sendChat(message, shown);
    text = '';
  }
</script>

<div class="chat">
  <div class="chips" role="group" aria-label={t('chat.filter')}>
    {#each followed as platform (platform)}
      <button
        class="chip"
        aria-pressed={!hidden.includes(platform)}
        onclick={() => toggle(platform)}
      >
        <PlatformLogo {platform} size={12} />{platformNames[platform]}
      </button>
    {/each}
  </div>
  {#if visible.length === 0}
    <p class="empty">
      <Icon icon={MessageSquare} size={18} />{t(followed.length ? 'chat.noMessages' : 'chat.none')}
    </p>
  {/if}
  <ol class="messages" aria-label={t('side.chat')}>
    {#each visible as message (`${message.platform}:${message.id}`)}
      <li class:event={message.kind === 'event'}>
        <span class="author">
          <PlatformLogo platform={message.platform} size={12} />{message.author}
          {#if message.kind === 'message' && chat.accounts.includes(message.platform)}
            <span class="tools">
              <IconButton
                icon={Trash2}
                label={t('chat.delete')}
                onclick={() => deleteMessage(message.platform, message.id)}
              />
              <IconButton
                icon={Clock}
                label={t('chat.timeout', { name: message.author })}
                onclick={() => timeoutAuthor(message.platform, message.authorId)}
              />
            </span>
          {/if}
        </span>
        <span class="text">{message.text}</span>
      </li>
    {/each}
  </ol>
  {#if missing}
    <div class="compose">
      <Button variant="primary" onclick={() => connectChat(missing)}>
        <Icon icon={Link2} />{t('dest.connect', { name: platformNames[missing] })}
      </Button>
    </div>
  {:else if shown.length > 0}
    <form class="compose" onsubmit={submit}>
      <Field bind:value={text} label={t('chat.message')} placeholder={t('chat.message')} />
      <IconButton icon={Send} label={t('chat.send')} submit />
    </form>
  {/if}
</div>

<style>
  .chat {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-sm);
    margin: 0 var(--space-lg);
    padding: var(--space-lg);
    border: 1px dashed var(--color-border-default);
    border-radius: var(--radius-md);
    color: var(--color-text-tertiary);
    font: var(--text-body);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: var(--space-md) var(--space-lg);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 var(--space-sm);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-full);
    background: none;
    color: var(--color-text-tertiary);
    font: var(--text-label);
    cursor: pointer;
  }

  .chip[aria-pressed='true'] {
    border-color: var(--color-border-default);
    color: var(--color-text-primary);
  }

  .messages {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-md);
    margin: 0;
    padding: var(--space-sm) var(--space-lg);
    overflow: auto;
    list-style: none;
  }

  li {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  li.event {
    padding: var(--space-sm) var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .author {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .tools {
    display: none;
    gap: var(--space-xs);
    margin-left: auto;
  }

  li:hover .tools {
    display: inline-flex;
  }

  .text {
    font: var(--text-body);
    font-size: calc(13px * var(--chat-scale, 1));
    overflow-wrap: anywhere;
  }

  .compose {
    display: flex;
    gap: var(--space-sm);
    padding: var(--space-md) var(--space-lg);
    border-top: 1px solid var(--color-border-subtle);
  }

  .compose > :global(input) {
    flex: 1;
  }
</style>
