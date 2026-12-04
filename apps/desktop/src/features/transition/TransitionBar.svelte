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
  import { takeScene } from '../scenes/selectScene';
  import { openView } from '../studio/studioStore.svelte';
  import { View } from '../studio/View';
  import MissingFileMark from './MissingFileMark.svelte';
  import QuickTransitionBar from './QuickTransitionBar.svelte';
  import TakeOptions from './TakeOptions.svelte';
  import { hasDuration } from './hasDuration';
  import { transitionOptions } from './transitionOptions';
  import { transitionState } from './transitionState.svelte';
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
  const cued = $derived(
    collection.preview !== null && collection.preview !== collection.program
      ? collection.preview
      : null,
  );
  const options = $derived(transitionOptions(transitions.list));
</script>

<div class="bar">
  {#if studioMode}<QuickTransitionBar {transitions} />{/if}
  <div class="row">
    <Select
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
      label={t('transition.windowTitle')}
      onclick={() => openView(View.Transitions)}
    />
    {#if studioMode}
      <span class="go">
        <Button
          variant="accent-subtle"
          disabled={!cued || transitionState.running}
          onclick={() => cued && takeScene(cued)}
        >
          <Icon icon={ArrowLeftRight} />{t('transition.take')}
        </Button>
        <TakeOptions />
      </span>
    {/if}
  </div>
</div>

<style>
  .bar {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-md);
  }

  .go {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    margin-left: auto;
  }
</style>
