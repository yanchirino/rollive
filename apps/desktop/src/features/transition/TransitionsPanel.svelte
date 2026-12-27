<script lang="ts">
  import DurationField from './DurationField.svelte';
  import { ArrowLeftRight, Settings2 } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Dock from '$src/shared/ui/Dock.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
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

<Dock
  title={t('transition.windowTitle')}
  icon={ArrowLeftRight}
  actionIcon={Settings2}
  actionLabel={t('transition.settings')}
  onaction={() => openView(View.Transitions)}
>
  <div class="controls">
    <div class="row">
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
    </div>
    {#if studioMode}
      <QuickTransitionBar {transitions} />
      <div class="row go">
        {#if toBlack}
          <Button onclick={() => runQuickTransition(toBlack.id)}>
            {t('transition.fadeToBlack')}
          </Button>
        {/if}
        <span class="take">
          <Button
            variant="accent-subtle"
            disabled={!isCued(collection) || transitionState.running}
            onclick={() => takeCued(collection)}
          >
            <Icon icon={ArrowLeftRight} />{t('transition.take')}
          </Button>
          <TakeOptions />
        </span>
      </div>
    {/if}
  </div>
</Dock>

<style>
  .controls {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    min-height: 100%;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-sm);
  }

  .row > :global(.field) {
    flex: 1 1 112px;
  }

  .row > :global(.number) {
    flex: 1 1 80px;
  }

  .go {
    margin-top: auto;
  }

  .go > :global(.btn) {
    flex: 1 1 auto;
  }

  .take {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    gap: var(--space-xs);
  }

  .take > :global(.btn) {
    flex: 1;
  }
</style>
