<script lang="ts">
  import Button from '$src/shared/ui/Button.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import SceneTransitionPicker from './SceneTransitionPicker.svelte';
  import { closeSceneTransition, sceneTransitionDialog } from './sceneTransitionState.svelte';

  interface Props {
    setup: Setup;
  }

  let { setup }: Props = $props();
  const scene = $derived(setup.scenes.scenes.find((s) => s.id === sceneTransitionDialog.scene));
</script>

{#snippet footer()}
  <Button variant="primary" onclick={closeSceneTransition}>{t('common.close')}</Button>
{/snippet}

{#if scene}
  <Window
    title={t('transition.sceneTitle', { name: scene.name })}
    width={520}
    compact
    onclose={closeSceneTransition}
    {footer}
  >
    <div class="form">
      <SceneTransitionPicker {scene} transitions={setup.transitions} form />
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
</style>
