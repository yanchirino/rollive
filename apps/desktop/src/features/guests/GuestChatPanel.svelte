<script lang="ts">
  import { MessageSquare, Send } from '@lucide/svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import ChatBubble from '$src/shared/ui/chat/ChatBubble.svelte';
  import { ChatRowKind } from '$src/shared/ui/chat/ChatRow';
  import DayDivider from '$src/shared/ui/chat/DayDivider.svelte';
  import { dayLabel } from '$src/shared/ui/chat/dayLabel';
  import { groupChat } from '$src/shared/ui/chat/groupChat';
  import { locale, t } from '$src/shared/i18n/translator.svelte';
  import { guestChat, sendGuestChat } from './guestChatStore.svelte';

  let text = $state('');
  let list = $state<HTMLOListElement | null>(null);
  const rows = $derived(groupChat(guestChat.entries));
  const days = $derived({ today: t('guestChat.today'), yesterday: t('guestChat.yesterday') });

  $effect(() => {
    if (rows.length && list) list.scrollTop = list.scrollHeight;
  });

  function submit(event: SubmitEvent) {
    event.preventDefault();
    void sendGuestChat(text);
    text = '';
  }
</script>

<div class="chat">
  {#if rows.length}
    <ol class="messages" bind:this={list}>
      {#each rows as row, index (index)}
        {#if row.kind === ChatRowKind.Day}
          <DayDivider label={dayLabel(row.day, days, locale())} />
        {:else}
          <ChatBubble
            entry={row.entry}
            first={row.first}
            author={row.entry.author ?? ''}
            locale={locale()}
          />
        {/if}
      {/each}
    </ol>
  {:else}
    <p class="empty"><Icon icon={MessageSquare} size={18} />{t('chat.noMessages')}</p>
  {/if}
  <form class="compose" onsubmit={submit}>
    <Field bind:value={text} label={t('chat.message')} placeholder={t('chat.message')} />
    <IconButton icon={Send} label={t('chat.send')} submit />
  </form>
</div>

<style>
  .chat {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }

  .messages {
    flex: 1;
    margin: 0;
    padding: var(--space-sm) var(--space-md) var(--space-md);
    overflow-y: auto;
    list-style: none;
  }

  .empty {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-body);
  }

  .compose {
    display: flex;
    gap: var(--space-sm);
    padding: var(--space-md);
    border-top: 1px solid var(--color-border-subtle);
  }

  .compose :global(.field) {
    flex: 1;
  }
</style>
