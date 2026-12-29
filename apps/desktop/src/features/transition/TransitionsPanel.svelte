<script lang="ts">
  import { ArrowLeftRight, Moon } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import DurationField from './DurationField.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import type { TransitionId } from '$src/shared/bindings/TransitionId';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import { setCurrentTransition, setTransitionDuration } from '../setups/setupStore.svelte';
  import { takeCued } from '../scenes/selectScene';
  import { openView } from '../studio/studioStore.svelte';
  import { View } from '../studio/View';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import { hasDuration } from './hasDuration';
  import { isCued } from './isCued';
  import { transitionOptions } from './transitionOptions';
  import { transitionState } from './transitionState.svelte';
  import { studio } from '../studio/studioStore.svelte';
  import { runQuickTransition } from './transitionCommands';

  interface Props {
    transitions: Transitions;
    collection: SceneCollection;
    studioMode: boolean;
  }

  const MANAGE_TRANSITIONS = '__manage_transitions__' as TransitionId;
  let { transitions, collection, studioMode }: Props = $props();
  const current = $derived(
    transitions.list.find((transition) => transition.id === transitions.current) ??
      transitions.list[0],
  );
  const toBlack = $derived(transitions.quick.find((quick) => quick.toBlack));
  const options = $derived([
    ...transitionOptions(transitions.list),
    { value: MANAGE_TRANSITIONS, label: t('transition.manage'), separatorBefore: true },
  ]);
  const takeDisabled = $derived(!isCued(collection) || transitionState.running);
  const takeHint = $derived(
    transitionState.running
      ? t('transition.takeRunning')
      : !isCued(collection)
        ? t('transition.takeNoCue')
        : undefined,
  );

  function choose(id: TransitionId) {
    if (id === MANAGE_TRANSITIONS) {
      openView(View.Transitions);
    } else {
      void setCurrentTransition(id);
    }
  }
</script>

<section class="transitions" aria-label={t('transition.windowTitle')}>
  <div class="row">
    <span class="kind">
      <Select
        value={transitions.current}
        label={t('transition.kind')}
        icon={ArrowLeftRight}
        {options}
        onchange={choose}
      />
    </span>
    {#if current && hasDuration(current.kind.type)}
      <span class="duration">
        <DurationField
          value={transitions.durationMs}
          label={t('transition.duration')}
          onchange={setTransitionDuration}
        />
      </span>
    {/if}
    {#if studioMode && toBlack}
      <span class="fade-black">
        <Tooltip text={t('transition.fadeToBlack')}>
          <Button
            variant={studio.programBlack ? 'accent-subtle' : 'secondary'}
            pressed={studio.programBlack}
            ariaLabel={t('transition.fadeToBlack')}
            onclick={() => runQuickTransition(toBlack.id)}
          >
            <Icon icon={Moon} size={14} /><span class="fade-label">
              {t('transition.fadeToBlack')}
            </span>
          </Button>
        </Tooltip>
      </span>
    {/if}
    {#if studioMode}
      <span class="take">
        <Tooltip text={t('transition.take')} hint={takeHint} placement={TooltipPlacement.Below}>
          <Button
            variant="primary"
            disabled={takeDisabled}
            ariaLabel={t('transition.take')}
            onclick={() => takeCued(collection)}
          >
            <span class="take-icon"><Icon icon={ArrowLeftRight} size={14} /></span>
            <span class="take-label">{t('transition.take')}</span>
          </Button>
        </Tooltip>
      </span>
    {/if}
  </div>
</section>

<style>
  .transitions {
    container: transition-bar / inline-size;
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-sm) var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  .row {
    display: flex;
    flex-wrap: nowrap;
    align-items: center;
    gap: var(--space-sm);
    min-width: 0;
  }

  .kind {
    display: flex;
    flex: 1 1 auto;
    min-width: 0;
  }

  .kind > :global(.field) {
    flex: 1;
    min-width: 0;
  }

  .duration {
    flex: 0 0 84px;
  }

  .duration :global(.number) {
    width: 84px;
  }

  .fade-black,
  .take {
    display: flex;
    flex: none;
  }

  .fade-black :global(.btn),
  .take :global(.btn) {
    padding: 0 var(--space-sm);
  }

  @container transition-bar (max-width: 480px) {
    .row {
      gap: var(--space-xs);
    }

    .duration {
      flex-basis: 72px;
    }

    .duration :global(.number) {
      width: 72px;
    }

    .kind :global(.lead) {
      display: none;
    }

    .kind :global(.select) {
      padding-right: 22px;
      padding-left: var(--space-sm);
    }

    .fade-label,
    .take-label {
      display: none;
    }

    .fade-black :global(.btn) {
      width: 32px;
      padding: 0;
    }

    .take :global(.btn) {
      width: 36px;
      padding: 0;
    }
  }
</style>
