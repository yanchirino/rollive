<script lang="ts">
  import { SlidersHorizontal } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import MissingFileMark from './MissingFileMark.svelte';
  import type { Transition } from '$src/shared/bindings/Transition';
  import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
  import PropertiesCard from './PropertiesCard.svelte';
  import FadeToColorProperties from './FadeToColorProperties.svelte';
  import LumaWipeProperties from './LumaWipeProperties.svelte';
  import MoveProperties from './MoveProperties.svelte';
  import SlideProperties from './SlideProperties.svelte';
  import StingerProperties from './StingerProperties.svelte';
  import SwipeProperties from './SwipeProperties.svelte';
  import { configureTransition } from './transitionCommands';
  import { transitionLabel } from './transitionLabel';
  import { isUnreadable } from './unreadableTransitions.svelte';

  interface Props {
    transition: Transition;
  }

  let { transition }: Props = $props();
  const missing = $derived(isUnreadable(transition.id));
  const configure = (kind: TransitionKind) => configureTransition(transition.id, kind);
</script>

{#snippet heading()}
  {#if missing}<MissingFileMark />{/if}
{/snippet}

<PropertiesCard title={transitionLabel(transition, t)} {heading}>
  {#if transition.kind.type === 'swipe'}
    <SwipeProperties kind={transition.kind} onchange={configure} />
  {:else if transition.kind.type === 'slide'}
    <SlideProperties kind={transition.kind} onchange={configure} />
  {:else if transition.kind.type === 'fadeToColor'}
    <FadeToColorProperties kind={transition.kind} onchange={configure} />
  {:else if transition.kind.type === 'lumaWipe'}
    <LumaWipeProperties kind={transition.kind} onchange={configure} />
  {:else if transition.kind.type === 'move'}
    <MoveProperties kind={transition.kind} onchange={configure} />
  {:else if transition.kind.type === 'stinger'}
    <StingerProperties kind={transition.kind} {missing} onchange={configure} />
  {:else}
    <p class="empty"><Icon icon={SlidersHorizontal} />{t('transition.noProperties')}</p>
  {/if}
</PropertiesCard>

<style>
  .empty {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-body);
  }
</style>
