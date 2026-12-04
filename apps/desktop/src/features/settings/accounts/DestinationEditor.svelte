<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Destination } from '$src/shared/bindings/Destination';

  interface Props {
    destination: Destination;
    onsave: (destination: Destination, key: string) => void;
    oncancel: () => void;
  }

  let { destination, onsave, oncancel }: Props = $props();
  // svelte-ignore state_referenced_locally
  let channel = $state(destination.channel);
  let key = $state('');
  const hasChat = $derived(destination.platform === 'twitch' || destination.platform === 'kick');

  function submit(event: SubmitEvent) {
    event.preventDefault();
    onsave({ ...destination, channel: channel.trim() }, key);
  }
</script>

<form class="editor" onsubmit={submit}>
  {#if hasChat}
    <Field bind:value={channel} label={t('dest.channel')} placeholder={t('dest.channel')} focus />
  {/if}
  <Field
    bind:value={key}
    label={t('dest.key')}
    placeholder={t('dest.key')}
    type="password"
    focus={!hasChat}
  />
  <div class="actions">
    <Button variant="ghost" onclick={oncancel}>{t('common.cancel')}</Button>
    <Button variant="primary" type="submit">{t('common.save')}</Button>
  </div>
</form>

<style>
  .editor {
    display: flex;
    gap: var(--space-sm);
    align-items: center;
    padding: var(--space-md) 14px;
    border-top: 1px solid var(--color-border-subtle);
  }

  .editor > :global(input) {
    flex: 1;
  }

  .actions {
    display: flex;
    gap: var(--space-xs);
  }
</style>
