<script lang="ts">
  import { Ban, Clock, MessageSquare, Send, Trash2 } from '@lucide/svelte';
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
  import {
    banAuthor,
    chat,
    deleteMessage,
    sendChat,
    timeoutAuthor,
    unbanAuthor,
    type BannedAuthor,
  } from './chatStore.svelte';

  interface Props {
    destinations: Destination[];
  }

  let { destinations }: Props = $props();
  let hidden = $state<Platform[]>([]);
  let text = $state('');
  let confirming = $state<BannedAuthor | null>(null);
  // Only YouTube offers a permanent ban through its API.
  const BANNABLE: readonly Platform[] = ['youtube'];

  const followed = $derived(chatPlatforms(destinations));
  const shown = $derived(followed.filter((p) => !hidden.includes(p)));
  const visible = $derived(chat.messages.filter((m) => shown.includes(m.platform)));
  const writable = $derived(shown.filter((p) => chat.accounts.includes(p)));
  const membersOnly = $derived(chat.membersOnly.filter((p) => shown.includes(p)));
  const banned = $derived(chat.banned.filter((b) => shown.includes(b.platform)));

  async function ban(target: BannedAuthor) {
    confirming = null;
    await banAuthor(target);
  }

  function toggle(platform: Platform) {
    hidden = hidden.includes(platform)
      ? hidden.filter((p) => p !== platform)
      : [...hidden, platform];
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    const message = text.trim();
    if (!message) return;
    await sendChat(message, writable);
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
  {#each membersOnly as platform (platform)}
    <p class="members">{t('chat.membersOnly', { name: platformNames[platform] })}</p>
  {/each}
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
              {#if BANNABLE.includes(message.platform)}
                <IconButton
                  icon={Ban}
                  label={t('chat.ban', { name: message.author })}
                  onclick={() => (confirming = message)}
                />
              {/if}
            </span>
          {/if}
        </span>
        <span class="text">{message.text}</span>
        {#if confirming && confirming.platform === message.platform && confirming.authorId === message.authorId}
          {@const target = { ...confirming, author: message.author }}
          <div
            class="confirm"
            role="alertdialog"
            aria-label={t('chat.banAsk', { name: target.author })}
          >
            <span>{t('chat.banAsk', { name: target.author })}</span>
            <span class="actions">
              <Button onclick={() => (confirming = null)}>{t('common.cancel')}</Button>
              <Button variant="live" onclick={() => ban(target)}>{t('chat.banConfirm')}</Button>
            </span>
          </div>
        {/if}
      </li>
    {/each}
  </ol>
  {#each banned as target (`${target.platform}:${target.authorId}`)}
    <p class="banned">
      {t('chat.banned', { name: target.author })}
      <button class="link" onclick={() => unbanAuthor(target)}>{t('chat.unban')}</button>
    </p>
  {/each}
  {#if writable.length > 0}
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
    position: relative;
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
    display: inline-flex;
    position: absolute;
    top: 0;
    right: 0;
    gap: var(--space-xs);
    opacity: 0;
  }

  li:hover .tools,
  li:focus-within .tools {
    opacity: 1;
  }

  .text {
    font: var(--text-body);
    font-size: calc(13px * var(--chat-scale, 1));
    overflow-wrap: anywhere;
  }

  .members {
    margin: 0 var(--space-lg) var(--space-sm);
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-md);
    background: var(--color-warning-subtle);
    color: var(--color-warning-default);
    font: var(--text-label);
  }

  .confirm {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    margin-top: var(--space-xs);
    padding: var(--space-md);
    border-radius: var(--radius-md);
    background: var(--color-live-subtle);
    font: var(--text-body-strong);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-sm);
  }

  .banned {
    display: flex;
    gap: var(--space-md);
    margin: 0;
    padding: var(--space-xs) var(--space-lg);
    color: var(--color-text-tertiary);
    font: var(--text-label);
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--color-accent-default);
    font: inherit;
    cursor: pointer;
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
