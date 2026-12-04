<script lang="ts">
  import DurationField from './DurationField.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { setTransitionDuration } from '../setups/setupStore.svelte';
  import QuickTransitionEditor from './QuickTransitionEditor.svelte';
  import QuickTransitionList from './QuickTransitionList.svelte';
  import SceneTransitionTable from './SceneTransitionTable.svelte';
  import TransitionList from './TransitionList.svelte';
  import TransitionProperties from './TransitionProperties.svelte';
  import type { TransitionsSelection } from './TransitionsSelection';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  const transitions = $derived(setup.transitions);
  // svelte-ignore state_referenced_locally
  let selection = $state<TransitionsSelection>({ type: 'transition', id: transitions.current });
  const transition = $derived(
    selection.type === 'transition'
      ? transitions.list.find((tr) => tr.id === selection.id)
      : undefined,
  );
  const quick = $derived(
    selection.type === 'quick' ? transitions.quick.find((q) => q.id === selection.id) : undefined,
  );
</script>

{#snippet footer()}
  <Button variant="primary" onclick={onclose}>{t('common.close')}</Button>
{/snippet}

<Window title={t('transition.windowTitle')} width={1280} {onclose} {footer}>
  <div class="body">
    <aside class="side">
      <section class="group">
        <h4>{t('transition.list')}</h4>
        <TransitionList
          {transitions}
          selected={selection.type === 'transition' ? selection.id : null}
          onselect={(id) => (selection = { type: 'transition', id })}
        />
        <div class="duration">
          <span>{t('transition.duration')}</span>
          <DurationField
            value={transitions.durationMs}
            label={t('transition.duration')}
            onchange={setTransitionDuration}
          />
        </div>
      </section>
      <section class="group">
        <h4>{t('transition.quick')}</h4>
        <QuickTransitionList
          {transitions}
          hotkeys={setup.hotkeys}
          selected={selection.type === 'quick' ? selection.id : null}
          onselect={(id) => (selection = { type: 'quick', id })}
        />
      </section>
    </aside>
    <div class="main">
      {#if transition}
        <TransitionProperties {transition} />
      {:else if quick}
        <QuickTransitionEditor {quick} {transitions} />
      {/if}
      <SceneTransitionTable collection={setup.scenes} {transitions} />
    </div>
  </div>
</Window>

<style>
  .body {
    display: grid;
    grid-template-columns: 300px 1fr;
    gap: var(--space-xl);
    padding: var(--space-xl);
    min-height: 0;
    overflow: auto;
  }

  .side,
  .main {
    display: flex;
    flex-direction: column;
    gap: var(--space-xl);
    min-width: 0;
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .duration {
    display: flex;
    justify-content: space-between;
    align-items: center;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  h4 {
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }
</style>
