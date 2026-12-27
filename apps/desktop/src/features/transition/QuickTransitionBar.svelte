<script lang="ts">
  import { Plus } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import { quickAddItems } from './quickAddItems';
  import { quickLabel } from './quickLabel';
  import { runQuickTransition } from './transitionCommands';

  interface Props {
    transitions: Transitions;
  }

  let { transitions }: Props = $props();
</script>

<div class="quick" role="group" aria-label={t('transition.quick')}>
  {#each transitions.quick as quick (quick.id)}
    <Button onclick={() => runQuickTransition(quick.id)}>
      {quickLabel(quick, transitions.list)}
    </Button>
  {/each}
  <Menu label={t('transition.quickAdd')} icon={Plus} items={quickAddItems(transitions)} />
</div>

<style>
  .quick {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-sm);
  }

  .quick > :global(.btn) {
    flex: 1 1 auto;
    height: 28px;
    padding: 0 var(--space-sm);
  }

  .quick :global(.trigger) {
    width: 28px;
    height: 28px;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
  }
</style>
