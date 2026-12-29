<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import type { TransitionId } from '$src/shared/bindings/TransitionId';
  import SceneTransitionTable from './SceneTransitionTable.svelte';
  import TransitionList from './TransitionList.svelte';
  import TransitionProperties from './TransitionProperties.svelte';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  const transitions = $derived(setup.transitions);
  // svelte-ignore state_referenced_locally
  let selected = $state<TransitionId>(transitions.current);
  const transition = $derived(transitions.list.find((tr) => tr.id === selected));
</script>

{#snippet footer()}
  <Button variant="primary" onclick={onclose}>{t('common.close')}</Button>
{/snippet}

<Window title={t('transition.windowTitle')} width={1280} {onclose} {footer}>
  <div class="body">
    <aside class="side">
      <section class="group">
        <h4>{t('transition.list')}</h4>
        <TransitionList {transitions} {selected} onselect={(id) => (selected = id)} />
      </section>
    </aside>
    <div class="main">
      {#if transition}
        <TransitionProperties {transition} />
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

  h4 {
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }
</style>
