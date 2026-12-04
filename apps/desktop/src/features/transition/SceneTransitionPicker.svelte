<script lang="ts">
  import DurationField from './DurationField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { TRANSITION_DURATION } from './TRANSITION_DURATION';
  import { hasDuration } from './hasDuration';
  import { setSceneTransition } from './transitionCommands';
  import { transitionOptions } from './transitionOptions';

  interface Props {
    scene: Scene;
    transitions: Transitions;
    /** Labelled rows, one under the other, instead of a table row. */
    form?: boolean;
  }

  /** Select value of "no transition of its own". */
  const DEFAULT = '';
  const NO_DURATION = '–';

  let { scene, transitions, form = false }: Props = $props();
  const override = $derived(scene.transition ?? null);
  const kind = $derived(transitions.list.find((tr) => tr.id === override?.id)?.kind.type);
  const timed = $derived(kind !== undefined && hasDuration(kind));
  const options = $derived([
    { value: DEFAULT, label: t('transition.default') },
    ...transitionOptions(transitions.list),
  ]);

  function choose(id: string) {
    const durationMs = override?.durationMs ?? TRANSITION_DURATION.default;
    void setSceneTransition(scene.id, id === DEFAULT ? null : { id, durationMs });
  }
</script>

{#snippet select()}
  <Select
    value={override?.id ?? DEFAULT}
    label={t('transition.sceneTransition', { name: scene.name })}
    {options}
    onchange={choose}
  />
{/snippet}

{#snippet duration()}
  {#if override && timed}
    <DurationField
      value={override.durationMs}
      label={t('transition.sceneDuration', { name: scene.name })}
      onchange={(durationMs) => setSceneTransition(scene.id, { id: override.id, durationMs })}
    />
  {:else}
    <span class="none">{NO_DURATION}</span>
  {/if}
{/snippet}

{#if form}
  <FormRow layout={FormRowLayout.Property} label={t('transition.kind')}>{@render select()}</FormRow>
  {#if override && timed}
    <FormRow layout={FormRowLayout.Property} label={t('transition.duration')}>
      {@render duration()}
    </FormRow>
  {/if}
{:else}
  <div class="picker">
    {@render select()}
    {@render duration()}
  </div>
{/if}

<style>
  .picker {
    display: grid;
    grid-template-columns: 200px 140px;
    align-items: center;
    gap: var(--space-md);
  }

  .none {
    display: flex;
    align-items: center;
    height: 32px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    color: var(--color-text-tertiary);
    font: var(--text-mono);
  }
</style>
