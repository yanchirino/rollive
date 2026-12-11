<script lang="ts">
  import type { Emoji } from 'emojibase';
  import Field from '$src/shared/ui/Field.svelte';
  import { locale, t } from '$src/shared/i18n/translator.svelte';
  import { loadEmojis, matches } from './emojis';

  interface Props {
    onpick: (emoji: string) => void;
  }

  let { onpick }: Props = $props();
  let emojis = $state<Emoji[]>([]);
  let query = $state('');

  const shown = $derived(emojis.filter((e) => matches(e, query)));

  $effect(() => {
    void loadEmojis(locale()).then((loaded) => (emojis = loaded));
  });
</script>

<div class="picker" role="dialog" aria-label={t('chat.emojis')}>
  <Field
    bind:value={query}
    label={t('chat.emojiSearch')}
    placeholder={t('chat.emojiSearch')}
    focus
  />
  <div class="grid">
    {#each shown as emoji (emoji.hexcode)}
      <button
        type="button"
        class="emoji"
        aria-label={emoji.label}
        title={emoji.label}
        onclick={() => onpick(emoji.emoji)}
      >
        {emoji.emoji}
      </button>
    {/each}
  </div>
</div>

<style>
  .picker {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    margin: 0 var(--space-lg);
    padding: var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(32px, 1fr));
    max-height: 180px;
    overflow: auto;
  }

  .emoji {
    height: 32px;
    padding: 0;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    font-size: 20px;
    cursor: pointer;
  }

  .emoji:hover,
  .emoji:focus-visible {
    background: var(--color-bg-hover);
  }
</style>
