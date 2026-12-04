<script lang="ts">
  import { Plus, Zap } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Hotkey } from '$src/shared/bindings/Hotkey';
  import type { QuickTransitionId } from '$src/shared/bindings/QuickTransitionId';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import { quickAddItems } from './quickAddItems';
  import { quickHotkey } from './quickHotkey';
  import { quickLabel } from './quickLabel';

  interface Props {
    transitions: Transitions;
    hotkeys: readonly Hotkey[];
    selected: QuickTransitionId | null;
    onselect: (id: QuickTransitionId) => void;
  }

  let { transitions, hotkeys, selected, onselect }: Props = $props();
</script>

<div class="list">
  {#if transitions.quick.length === 0}
    <p class="empty"><Icon icon={Zap} />{t('transition.noQuick')}</p>
  {:else}
    <ul aria-label={t('transition.quick')}>
      {#each transitions.quick as quick (quick.id)}
        {@const keys = quickHotkey(hotkeys, quick.id)}
        <li class:selected={quick.id === selected}>
          <button
            class="name"
            aria-current={quick.id === selected}
            onclick={() => onselect(quick.id)}
          >
            {quickLabel(quick, transitions.list)}
            {#if keys.length}<kbd>{keys.join('')}</kbd>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="actions">
    <Menu label={t('transition.quickAdd')} icon={Plus} items={quickAddItems(transitions)} />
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
    height: 34px;
    padding: 0 var(--space-md);
    border: none;
    background: none;
    color: var(--color-text-primary);
    font: var(--text-body);
    text-align: left;
    cursor: pointer;
  }

  kbd {
    padding: 2px var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-sm);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
    font: var(--text-mono-small);
  }

  .empty {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: 0;
    padding: var(--space-md);
    color: var(--color-text-tertiary);
    font: var(--text-body);
  }

  .actions {
    display: flex;
  }
</style>
