<script lang="ts">
  import { Plus, X } from '@lucide/svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import MissingFileMark from './MissingFileMark.svelte';
  import type { Transition } from '$src/shared/bindings/Transition';
  import type { TransitionId } from '$src/shared/bindings/TransitionId';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import { ADDABLE_KINDS } from './ADDABLE_KINDS';
  import {
    addTransition,
    duplicateTransition,
    removeTransition,
    renameTransition,
  } from './transitionCommands';
  import { kindLabel, transitionLabel } from './transitionLabel';
  import { isUnreadable } from './unreadableTransitions.svelte';

  interface Props {
    transitions: Transitions;
    selected: TransitionId | null;
    onselect: (id: TransitionId) => void;
  }

  let { transitions, selected, onselect }: Props = $props();
  let renaming = $state<{ id: TransitionId; name: string }>();
  const chosen = $derived(transitions.list.find((tr) => tr.id === selected));
  const builtIn = (transition: Transition) =>
    transition.kind.type === 'cut' || transition.kind.type === 'fade';

  const addItems = $derived(
    ADDABLE_KINDS.map((type) => ({
      label: t(kindLabel(type)),
      onselect: async () => {
        const added = await addTransition(type, transitions);
        if (added) onselect(added.id);
      },
    })),
  );

  async function remove(transition: Transition) {
    await removeTransition(transition.id);
    const last = transitions.list.filter((tr) => tr.id !== transition.id).at(-1);
    if (last) onselect(last.id);
  }

  async function commitRename(event: SubmitEvent) {
    event.preventDefault();
    const pending = renaming;
    renaming = undefined;
    if (pending?.name.trim()) await renameTransition(pending.id, pending.name.trim());
  }

  function oncontextmenu(event: MouseEvent, transition: Transition) {
    onselect(transition.id);
    const fixed = builtIn(transition);
    openContextMenu(event, [
      {
        label: t('transition.rename'),
        disabled: fixed,
        onselect: () => (renaming = { id: transition.id, name: transitionLabel(transition, t) }),
      },
      {
        label: t('transition.duplicate'),
        disabled: fixed,
        onselect: async () => {
          const copy = await duplicateTransition(transition, transitions);
          if (copy) onselect(copy.id);
        },
      },
      { label: t('transition.properties'), onselect: () => onselect(transition.id) },
      {
        label: t('transition.removeItem'),
        danger: true,
        disabled: fixed,
        separated: true,
        onselect: () => remove(transition),
      },
    ]);
  }
</script>

<div class="list">
  <ul aria-label={t('transition.list')}>
    {#each transitions.list as transition (transition.id)}
      <li class:selected={transition.id === selected}>
        {#if renaming?.id === transition.id}
          <form class="rename" onsubmit={commitRename}>
            <Field bind:value={renaming.name} label={t('transition.rename')} focus />
          </form>
        {:else}
          <button
            class="name"
            aria-current={transition.id === selected}
            onclick={() => onselect(transition.id)}
            oncontextmenu={(event) => oncontextmenu(event, transition)}
          >
            {transitionLabel(transition, t)}
            {#if isUnreadable(transition.id)}<MissingFileMark />{/if}
          </button>
        {/if}
      </li>
    {/each}
  </ul>
  <div class="actions">
    <Menu label={t('transition.add')} icon={Plus} items={addItems} />
    <IconButton
      icon={X}
      label={t('transition.remove')}
      disabled={!chosen || builtIn(chosen)}
      onclick={() => chosen && remove(chosen)}
    />
  </div>
</div>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0;
    padding: var(--space-xs);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    list-style: none;
  }

  li {
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
  }

  li.selected {
    border-color: var(--color-accent-default);
    background: var(--color-accent-subtle);
  }

  .name {
    display: flex;
    justify-content: space-between;
    align-items: center;
    width: 100%;
    height: 30px;
    padding: 0 var(--space-md);
    border: none;
    background: none;
    color: var(--color-text-primary);
    font: var(--text-body);
    text-align: left;
    cursor: pointer;
  }

  .rename {
    display: flex;
  }

  .actions {
    display: flex;
    gap: var(--space-xs);
  }
</style>
