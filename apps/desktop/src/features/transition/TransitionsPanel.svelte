<script lang="ts">
  import DurationField from './DurationField.svelte';
  import { ArrowLeftRight, Settings2 } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import type { TransitionId } from '$src/shared/bindings/TransitionId';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import { setCurrentTransition, setTransitionDuration } from '../setups/setupStore.svelte';
  import { takeCued } from '../scenes/selectScene';
  import { openView } from '../studio/studioStore.svelte';
  import { View } from '../studio/View';
  import MissingFileMark from './MissingFileMark.svelte';
  import QuickTransitionBar from './QuickTransitionBar.svelte';
  import TakeOptions from './TakeOptions.svelte';
  import { hasDuration } from './hasDuration';
  import { isCued } from './isCued';
  import { transitionOptions } from './transitionOptions';
  import { transitionState } from './transitionState.svelte';
  import { runQuickTransition } from './transitionCommands';
  import { isUnreadable } from './unreadableTransitions.svelte';

  interface Props {
    transitions: Transitions;
    collection: SceneCollection;
    studioMode: boolean;
  }

  let { transitions, collection, studioMode }: Props = $props();
  const current = $derived(
    transitions.list.find((tr) => tr.id === transitions.current) ?? transitions.list[0],
  );
  const toBlack = $derived(transitions.quick.find((quick) => quick.toBlack));
  const options = $derived(transitionOptions(transitions.list));
</script>

<section class="transitions" aria-label={t('transition.windowTitle')}>
  {#if studioMode}<QuickTransitionBar {transitions} />{/if}
  <div class="row">
    <div class="group kind">
      <Select
        icon={ArrowLeftRight}
        value={transitions.current}
        label={t('transition.kind')}
        {options}
        onchange={(id: TransitionId) => setCurrentTransition(id)}
      />
      {#if current && isUnreadable(current.id)}<MissingFileMark />{/if}
      {#if current && hasDuration(current.kind.type)}
        <DurationField
          value={transitions.durationMs}
          label={t('transition.duration')}
          onchange={setTransitionDuration}
        />
      {/if}
      <IconButton
        icon={Settings2}
        label={t('transition.settings')}
        onclick={() => openView(View.Transitions)}
      />
    </div>
    {#if studioMode}
      <div class="group go">
        {#if toBlack}
          <Button onclick={() => runQuickTransition(toBlack.id)}>
            {t('transition.fadeToBlack')}
          </Button>
        {/if}
        <Button
          variant="accent-subtle"
          disabled={!isCued(collection) || transitionState.running}
          onclick={() => takeCued(collection)}
        >
          <Icon icon={ArrowLeftRight} />{t('transition.take')}
        </Button>
        <TakeOptions />
      </div>
    {/if}
  </div>
</section>

<style>
  .transitions {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-sm);
  }

  .group {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .kind {
    flex: 1 1 236px;
  }

  .kind > :global(.field) {
    flex: 1;
    min-width: 0;
  }

  .kind > :global(.number) {
    width: 84px;
  }

  .go {
    flex: 1 1 auto;
  }

  .go > :global(.btn) {
    flex: 1 1 auto;
    padding: 0 var(--space-md);
  }
</style>
