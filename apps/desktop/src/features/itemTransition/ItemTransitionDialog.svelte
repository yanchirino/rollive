<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { applySceneCommand } from '../setups/setupStore.svelte';
  import { ITEM_TRANSITION_KINDS, type ItemTransitionKind } from './ITEM_TRANSITION_KINDS';
  import { NO_TRANSITION } from './NO_TRANSITION';
  import { TransitionPhase } from './TransitionPhase';
  import { closeItemTransition, itemTransitionDialog } from './itemTransitionState.svelte';

  interface Props {
    setup: Setup;
  }

  let { setup }: Props = $props();
  const edited = $derived(itemTransitionDialog.open);
  const item = $derived(
    setup.scenes.scenes
      .find((s) => s.id === edited?.scene)
      ?.items.find((i) => i.id === edited?.item),
  );
  const source = $derived(setup.scenes.sources.find((s) => s.id === item?.source));
  const current = $derived(
    edited?.phase === TransitionPhase.Show ? item?.showTransition : item?.hideTransition,
  );
  type Choice = ItemTransitionKind | typeof NO_TRANSITION;
  // svelte-ignore state_referenced_locally
  const saved = current?.kind.type;
  let kind = $state<Choice>(saved === 'cut' || saved === 'fade' ? saved : NO_TRANSITION);
  // svelte-ignore state_referenced_locally
  let duration = $state(String(current?.durationMs ?? setup.transitions.durationMs));
  const options = $derived([
    { value: NO_TRANSITION as Choice, label: t('itemTransition.none') },
    ...ITEM_TRANSITION_KINDS.map((value) => ({
      value: value as Choice,
      label: t(`transition.${value}`),
    })),
  ]);

  async function accept() {
    if (!edited) return;
    const ms = Math.max(0, Math.round(Number(duration) || 0));
    const transition = kind === NO_TRANSITION ? null : { kind: { type: kind }, durationMs: ms };
    const { scene, item: id } = edited;
    await applySceneCommand(
      edited.phase === TransitionPhase.Show
        ? { op: 'setShowTransition', scene, item: id, transition }
        : { op: 'setHideTransition', scene, item: id, transition },
    );
    closeItemTransition();
  }
</script>

{#snippet footer()}
  <Button onclick={closeItemTransition}>{t('common.cancel')}</Button>
  <Button variant="primary" onclick={accept}>{t('settings.accept')}</Button>
{/snippet}

{#if edited && source}
  <Window
    title={t(
      edited.phase === TransitionPhase.Show
        ? 'itemTransition.showTitle'
        : 'itemTransition.hideTitle',
      { name: source.name },
    )}
    width={460}
    compact
    onclose={closeItemTransition}
    {footer}
  >
    <div class="form">
      <label class="field">
        <span>{t('transition.kind')}</span>
        <Select value={kind} label={t('transition.kind')} {options} onchange={(v) => (kind = v)} />
      </label>
      {#if kind !== NO_TRANSITION && kind !== 'cut'}
        <label class="field">
          <span>{t('transition.duration')}</span>
          <Field
            bind:value={duration}
            label={t('transition.duration')}
            type="number"
            mono
            suffix={t('units.ms')}
          />
        </label>
      {/if}
    </div>
  </Window>
{/if}

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    padding: var(--space-xl);
  }

  .field {
    display: grid;
    grid-template-columns: 120px 1fr;
    align-items: center;
    gap: var(--space-md);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }
</style>
