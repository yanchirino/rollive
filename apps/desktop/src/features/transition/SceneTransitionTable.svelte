<script lang="ts">
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import { listedScenes } from '../scenes/listedScenes';
  import SceneTransitionPicker from './SceneTransitionPicker.svelte';

  interface Props {
    collection: SceneCollection;
    transitions: Transitions;
  }

  let { collection, transitions }: Props = $props();
</script>

<section class="table" aria-label={t('transition.perScene')}>
  <h4>{t('transition.perScene')}</h4>
  <div class="card">
    <div class="row head">
      <span>{t('transition.scene')}</span>
      <span class="columns">
        <span>{t('transition.sceneColumn')}</span><span>{t('transition.duration')}</span>
      </span>
    </div>
    {#each listedScenes(collection) as scene (scene.id)}
      <div class="row">
        <span class="name">{scene.name}</span>
        <SceneTransitionPicker {scene} {transitions} />
      </div>
    {/each}
  </div>
</section>

<style>
  .table {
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

  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-lg) var(--space-xl);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-md);
  }

  .head {
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .columns {
    display: grid;
    grid-template-columns: 200px 140px;
    gap: var(--space-md);
  }

  .name {
    overflow: hidden;
    color: var(--color-text-primary);
    font: var(--text-body-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
