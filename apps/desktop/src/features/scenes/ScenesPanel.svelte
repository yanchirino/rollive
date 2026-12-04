<script lang="ts">
  import { openView, studio } from '../studio/studioStore.svelte';
  import { View } from '../studio/View';
  import { Clapperboard, GripVertical } from '@lucide/svelte';
  import Badge from '$src/shared/ui/Badge.svelte';
  import Dock from '$src/shared/ui/Dock.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import { reorderable } from '$src/shared/ui/reorder';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import type { SceneId } from '$src/shared/bindings/SceneId';
  import { applySceneCommand } from '../setups/setupStore.svelte';
  import { sceneShortcut } from './sceneShortcut';
  import { selectScene } from './selectScene';
  import { listedScenes } from './listedScenes';
  import { openSceneTransition } from '../transition/sceneTransitionState.svelte';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { projectorMenu } from '../projector/projectorMenu';

  interface Props {
    collection: SceneCollection;
  }

  let { collection }: Props = $props();
  let renaming = $state<{ scene: SceneId; name: string }>();
  const scenes = $derived(listedScenes(collection));

  function move(from: number, to: number) {
    return applySceneCommand({ op: 'moveScene', from, to });
  }

  async function commitRename(event: SubmitEvent) {
    event.preventDefault();
    const pending = renaming;
    renaming = undefined;
    if (pending?.name.trim()) {
      await applySceneCommand({
        op: 'renameScene',
        scene: pending.scene,
        name: pending.name.trim(),
      });
    }
  }

  function menuItems(scene: Scene) {
    return [
      {
        label: t('scenes.rename'),
        onselect: () => (renaming = { scene: scene.id, name: scene.name }),
      },
      { label: t('transition.sceneMenu'), onselect: () => openSceneTransition(scene.id) },
      {
        label: t('scenes.delete'),
        danger: true,
        disabled: scenes.length === 1,
        onselect: () => applySceneCommand({ op: 'removeScene', scene: scene.id }),
      },
    ];
  }
</script>

<Dock
  title={t('scenes.title')}
  icon={Clapperboard}
  actionLabel={t('scenes.add')}
  onaction={() => openView(View.CreateScene)}
>
  <ul>
    {#each scenes as scene, index (scene.id)}
      {@const program = scene.id === collection.program}
      {@const preview = studio.studioMode && scene.id === collection.preview}
      <li
        class="row"
        class:program
        class:preview={preview && !program}
        use:reorderable={{ index, onmove: move }}
        oncontextmenu={(e) =>
          openContextMenu(e, [
            ...menuItems(scene),
            projectorMenu({ type: 'scene', scene: scene.id }, true),
          ])}
      >
        <span class="grip" title={t('scenes.dragHandle')}>
          <Icon icon={GripVertical} size={14} />
        </span>
        {#if renaming?.scene === scene.id}
          <form class="rename" onsubmit={commitRename}>
            <Field bind:value={renaming.name} label={t('scenes.rename')} focus />
          </form>
        {:else}
          <button class="name" onclick={() => selectScene(scene.id)}>{scene.name}</button>
        {/if}
        {#if program}
          <span title={t('scenes.programHint')}>
            <Badge tone="accent">{t('scenes.pgm')}</Badge>
          </span>
        {:else if preview}
          <span title={t('scenes.previewHint')}><Badge>{t('scenes.pvw')}</Badge></span>
        {:else}
          <span class="key">{sceneShortcut(index)}</span>
        {/if}
        <Menu label={t('scenes.menu')} items={menuItems(scene)} />
      </li>
    {/each}
  </ul>
</Dock>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 36px;
    padding: 0 var(--space-xs) 0 6px;
    border: 1px solid transparent;
    border-radius: var(--radius-md);
    color: var(--color-text-secondary);
  }

  .row:hover {
    background: var(--color-bg-hover);
  }

  .row.program {
    border-color: color-mix(in srgb, var(--color-program) 50%, transparent);
    background: var(--color-program-subtle);
    color: var(--color-text-primary);
    font-weight: 600;
  }

  .row.preview {
    border-color: color-mix(in srgb, var(--color-preview) 50%, transparent);
    background: var(--color-preview-subtle);
    color: var(--color-text-primary);
    font-weight: 600;
  }

  .grip {
    display: flex;
    color: var(--color-text-tertiary);
    cursor: grab;
  }

  .name {
    flex: 1;
    min-width: 0;
    height: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 0;
    border: none;
    background: none;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .rename {
    display: flex;
    flex: 1;
  }

  .key {
    font: var(--text-mono-small);
    color: var(--color-text-tertiary);
  }
</style>
