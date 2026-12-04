<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SetupKind } from '$src/shared/bindings/SetupKind';
  import { setupKindOptions } from './setupKinds';
  import { createSetup, isNameTaken } from './setupStore.svelte';

  interface Props {
    oncreated: (name: string) => void;
    oncancel: () => void;
  }

  let { oncreated, oncancel }: Props = $props();
  let name = $state('');
  let kind = $state<SetupKind | null>(null);

  const options = setupKindOptions();
  const taken = $derived(isNameTaken(name));
  const valid = $derived(name.trim() !== '' && kind !== null && !taken);

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!valid || !kind) return;
    await createSetup(name, kind);
    oncreated(name.trim());
  }
</script>

<form class="new" onsubmit={submit}>
  <Field
    bind:value={name}
    label={t('setups.name')}
    placeholder={t('setups.name')}
    focus
    invalid={taken}
  />
  {#if taken}<p class="error">{t('setups.nameTaken')}</p>{/if}
  <Segmented {options} bind:value={kind} label={t('setups.kind')} accent />
  <div class="actions">
    <Button variant="ghost" onclick={oncancel}>{t('common.cancel')}</Button>
    <Button variant="primary" type="submit" disabled={!valid}>{t('setups.create')}</Button>
  </div>
</form>

<style>
  .new {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    padding: var(--space-md);
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-lg);
    background: var(--color-bg-raised);
  }

  .error {
    margin: calc(var(--space-xs) * -1) 0 0;
    font: var(--text-label);
    color: var(--color-live-default);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-sm);
  }
</style>
