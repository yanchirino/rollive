<script lang="ts">
  import { SendHorizontal, X } from '@lucide/svelte';
  import { locale, t } from '$src/shared/i18n/translator';
  import Icon from '$ui/Icon.svelte';
  import ChatBubble from '$ui/chat/ChatBubble.svelte';
  import { ChatRowKind } from '$ui/chat/ChatRow';
  import DayDivider from '$ui/chat/DayDivider.svelte';
  import { dayLabel } from '$ui/chat/dayLabel';
  import { groupChat } from '$ui/chat/groupChat';
  import { sendChat, session } from '../session/session.svelte';
  import { chat, toggleChat } from './chat.svelte';

  let text = $state('');
  let list = $state<HTMLOListElement | null>(null);
  let rows = $derived(groupChat(chat.entries));
  const days = { today: t('chat.today'), yesterday: t('chat.yesterday') };

  $effect(() => {
    if (rows.length && list) list.scrollTop = list.scrollHeight;
  });

  function submit(event: SubmitEvent) {
    event.preventDefault();
    sendChat(text);
    text = '';
  }
</script>

<aside class="panel" aria-label={t('chat.title')}>
  <header>
    <h2>{t('chat.title')}</h2>
    <button class="close" aria-label={t('chat.close')} title={t('chat.close')} onclick={toggleChat}>
      <Icon icon={X} size={18} />
    </button>
  </header>
  <ol class="lines" bind:this={list}>
    {#each rows as row, index (index)}
      {#if row.kind === ChatRowKind.Day}
        <DayDivider label={dayLabel(row.day, days, locale)} />
      {:else}
        <ChatBubble
          entry={row.entry}
          first={row.first}
          author={row.entry.author ?? (session.studio || t('chat.host'))}
          {locale}
        />
      {/if}
    {/each}
  </ol>
  <form class="compose" onsubmit={submit}>
    <input bind:value={text} aria-label={t('chat.message')} placeholder={t('chat.message')} />
    <button class="send" type="submit" aria-label={t('chat.send')} title={t('chat.send')}>
      <Icon icon={SendHorizontal} size={18} />
    </button>
  </form>
</aside>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-xl);
    background: var(--color-bg-surface);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 var(--space-sm);
  }

  h2 {
    margin: 0;
    font: var(--text-heading);
  }

  .close,
  .send {
    display: grid;
    padding: var(--space-xs);
    border: none;
    background: none;
    color: var(--color-text-primary);
  }

  .lines {
    flex: 1;
    margin: var(--space-md) 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  .compose {
    display: flex;
    align-items: center;
    height: 48px;
    padding: 0 var(--space-sm) 0 var(--space-lg);
    border-radius: var(--radius-full);
    background: var(--color-bg-raised);
  }

  input {
    flex: 1;
    min-width: 0;
    border: none;
    background: none;
    color: var(--color-text-primary);
    font: var(--text-body);
    outline: none;
  }
</style>
