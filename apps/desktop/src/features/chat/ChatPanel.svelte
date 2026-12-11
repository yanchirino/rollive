<script lang="ts">
  import { Ban, Clock, MessageSquare, Trash2, TriangleAlert } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { ChatReach } from '$src/shared/bindings/ChatReach';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Destination } from '$src/shared/bindings/Destination';
  import type { Platform } from '$src/shared/bindings/Platform';
  import PlatformLogo from '../streaming/PlatformLogo.svelte';
  import ChatBadge from './ChatBadge.svelte';
  import ChatParts from './ChatParts.svelte';
  import ChatComposer from './ChatComposer.svelte';
  import { lengthLimit } from './chatLength';
  import { platformNames } from '../streaming/platforms';
  import { chatPlatforms } from './chatPlatforms';
  import {
    accountOf,
    banAuthor,
    chat,
    deleteMessage,
    isOwnLine,
    isOwnMessage,
    sendChat,
    timeoutAuthor,
    unbanAuthor,
    type BannedAuthor,
    type ChatLine,
    type Delivery,
  } from './chatStore.svelte';

  interface Props {
    destinations: Destination[];
  }

  let { destinations }: Props = $props();
  let hidden = $state<Platform[]>([]);
  let confirming = $state<BannedAuthor | null>(null);
  // Only YouTube offers a permanent ban through its API.
  const BANNABLE: readonly Platform[] = ['youtube'];

  const followed = $derived(chatPlatforms(destinations));
  const shown = $derived(followed.filter((p) => !hidden.includes(p)));
  const visible = $derived(
    chat.messages.filter((line) =>
      isOwnLine(line)
        ? line.deliveries.some((d) => shown.includes(d.platform))
        : shown.includes(line.platform),
    ),
  );

  const keyOf = (line: ChatLine) => (isOwnLine(line) ? line.id : `${line.platform}:${line.id}`);

  const deliveryLabel = (delivery: Delivery) =>
    delivery.error
      ? t('chat.refused', { name: platformNames[delivery.platform], error: delivery.error })
      : platformNames[delivery.platform];
  const writable = $derived(shown.filter((p) => accountOf(p)?.reach === 'open'));
  const CLOSED: Record<Exclude<ChatReach, 'open'>, MessageKey> = {
    notLive: 'chat.notLive',
    expired: 'chat.expired',
  };
  const closedReason = (platform: Platform) => {
    const reach = accountOf(platform)?.reach;
    return reach && reach !== 'open' ? t(CLOSED[reach]) : null;
  };
  const limit = $derived(lengthLimit(writable));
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
</script>

<div class="chat">
  <div class="chips" role="group" aria-label={t('chat.filter')}>
    {#each followed as platform (platform)}
      {@const reason = closedReason(platform)}
      <button
        class="chip"
        aria-pressed={!hidden.includes(platform)}
        onclick={() => toggle(platform)}
      >
        <PlatformLogo {platform} size={12} />{platformNames[platform]}
        {#if reason}
          <Tooltip text={reason} placement={TooltipPlacement.Below}>
            <span class="closed" role="img" aria-label={reason}>
              <Icon icon={TriangleAlert} size={12} />
            </span>
          </Tooltip>
        {/if}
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
    {#each visible as line (keyOf(line))}
      {#if isOwnLine(line)}
        <li>
          <span class="author">
            {#each line.deliveries as delivery (delivery.platform)}
              <span
                class="delivery {delivery.state}"
                role="img"
                aria-label={deliveryLabel(delivery)}
                title={deliveryLabel(delivery)}
              >
                <PlatformLogo platform={delivery.platform} size={12} />
              </span>
            {/each}
            <span class="you">{t('chat.you')}</span>
          </span>
          <span class="text">{line.text}</span>
        </li>
      {:else}
        {@const message = line}
        {@const own = isOwnMessage(message)}
        <li
          class={message.amount ? `paid ${message.platform}` : ''}
          class:event={message.kind === 'event'}
        >
          <span class="author">
            <PlatformLogo platform={message.platform} size={12} />
            {#if own}
              <span class="you">{t('chat.you')}</span>
            {:else}
              {#each message.badges as badge, index (index)}
                <ChatBadge {badge} />
              {/each}
              <span class="name" class:colored={message.color} style:color={message.color}>
                {message.author}
              </span>
            {/if}
            {#if message.amount}
              <span class="amount">{message.amount}</span>
            {/if}
            {#if message.kind === 'message' && !own && accountOf(message.platform)}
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
          {#if message.parts.length > 0}
            <span class="text"><ChatParts parts={message.parts} /></span>
          {/if}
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
      {/if}
    {/each}
  </ol>
  {#each banned as target (`${target.platform}:${target.authorId}`)}
    <p class="banned">
      {t('chat.banned', { name: target.author })}
      <button class="link" onclick={() => unbanAuthor(target)}>{t('chat.unban')}</button>
    </p>
  {/each}
  {#if followed.length > 0}
    <ChatComposer {limit} targets={writable} onsend={(message) => sendChat(message, writable)} />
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

  .closed {
    display: inline-flex;
    color: var(--color-warning-default);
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
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .you {
    color: var(--color-accent-default);
    font-weight: 700;
  }

  .delivery {
    display: inline-flex;
  }

  .delivery.sending {
    opacity: 0.35;
  }

  .delivery.failed :global(svg),
  .delivery.failed :global(path) {
    fill: var(--color-live-default);
  }

  .colored {
    font-weight: 700;
  }

  .amount {
    margin-left: auto;
    font-weight: 700;
  }

  li.paid {
    border-left: 3px solid var(--paid-color);
  }

  li.paid .amount {
    color: var(--paid-color);
  }

  li.paid.youtube {
    --paid-color: var(--color-warning-default);

    background: var(--color-warning-subtle);
  }

  li.paid.twitch {
    --paid-color: var(--color-brand-twitch);
  }

  li.paid.kick {
    --paid-color: var(--color-brand-kick);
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
</style>
