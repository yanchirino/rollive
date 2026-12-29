<script lang="ts">
  import { openView, studio } from '../studio/studioStore.svelte';
  import { View } from '../studio/View';
  import { Clapperboard, EllipsisVertical, GripVertical, Link2 } from '@lucide/svelte';
  import Badge from '$src/shared/ui/Badge.svelte';
  import Dock from '$src/shared/ui/Dock.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import { sortable } from '$src/shared/ui/sortable';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Hotkey } from '$src/shared/bindings/Hotkey';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import type { SceneId } from '$src/shared/bindings/SceneId';
  import { applySceneCommand } from '../setups/setupStore.svelte';
  import { sceneShortcut } from './sceneShortcut';
  import { selectScene } from './selectScene';
  import { listedScenes } from './listedScenes';
  import { openSceneTransition } from '../transition/sceneTransitionState.svelte';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { canvasFormats } from '../studio/canvasFormats';
  import { StudioCanvas } from '../studio/StudioCanvas';
  import { projectorMenu } from '../projector/projectorMenu';

  interface Props {
    collection: SceneCollection;
    canvas?: StudioCanvas;
    hotkeys?: readonly Hotkey[];
  }

  let { collection, canvas = StudioCanvas.Main, hotkeys = [] }: Props = $props();
  let renaming = $state<{ scene: SceneId; name: string }>();
  const vertical = $derived(canvas === StudioCanvas.Vertical);
  const scenes = $derived(listedScenes(collection, canvas));
  const shown = $derived((vertical && collection.vertical) || collection);
  const format = $derived(collection.vertical ? canvasFormats[canvas] : undefined);

  function move(from: number, to: number) {
    const indexOf = (row: number) => collection.scenes.findIndex((s) => s.id === scenes[row]?.id);
    return applySceneCommand({ op: 'moveScene', from: indexOf(from), to: indexOf(to) });
  }

  function add() {
    if (!vertical) return openView(View.CreateScene);
    const name = t('scenes.newName', { n: scenes.length + 1 });
    return applySceneCommand({ op: 'addVerticalScene', name });
  }

  function choose(scene: SceneId) {
    studio.canvas = canvas;
    return selectScene(scene);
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

  /** While linked, both canvases run the transition of the main scene in the same row. */
  function transitionScene(scene: Scene): SceneId {
    const linked = vertical && collection.vertical?.linked;
    const paired = linked ? listedScenes(collection)[scenes.indexOf(scene)] : undefined;
    return (paired ?? scene).id;
  }

  function menuItems(scene: Scene) {
    return [
      {
        label: t('scenes.rename'),
        onselect: () => (renaming = { scene: scene.id, name: scene.name }),
      },
      {
        label: t('transition.sceneMenu'),
        onselect: () => openSceneTransition(transitionScene(scene)),
      },
      {
        label: t('scenes.delete'),
        danger: true,
        disabled: scenes.length === 1,
        onselect: () => applySceneCommand({ op: 'removeScene', scene: scene.id }),
      },
    ];
  }
</script>

{#snippet link()}
  {#if vertical && collection.vertical}
    {@const linked = collection.vertical.linked}
    <span class="link">
      <IconButton
        icon={Link2}
        label={t(linked ? 'studio.unlink' : 'studio.link')}
        tooltip={t('studio.linkHint')}
        placement={TooltipPlacement.Below}
        active={linked}
        onclick={() => applySceneCommand({ op: 'linkVertical', linked: !linked })}
      />
    </span>
  {/if}
{/snippet}

<Dock
  title={t('scenes.title')}
  detail={format && t(format.label)}
  icon={format?.icon ?? Clapperboard}
  actionLabel={t('scenes.add')}
  onaction={add}
  controls={link}
>
  <ul use:sortable={move}>
    {#each scenes as scene (scene.id)}
      {@const program = scene.id === shown.program}
      {@const preview = studio.studioMode && scene.id === shown.preview}
      <li
        class="row"
        class:program
        class:preview={preview && !program}
        class:renaming={renaming?.scene === scene.id}
        oncontextmenu={(e) =>
          openContextMenu(e, [
            ...menuItems(scene),
            projectorMenu({ type: 'scene', scene: scene.id }, true),
          ])}
      >
        <span class="grip" title={t('scenes.dragHandle')}>
          <Icon icon={GripVertical} size={12} />
        </span>
        {#if renaming?.scene === scene.id}
          <form class="rename" onsubmit={commitRename}>
            <Field
              bind:value={renaming.name}
              label={t('scenes.rename')}
              focus
              oncancel={() => (renaming = undefined)}
            />
          </form>
        {:else}
          <button class="name" title={scene.name} onclick={() => choose(scene.id)}>
            {scene.name}
          </button>
        {/if}
        {#if program}
          <span title={t('scenes.programHint')}>
            <Badge tone="accent">{t('scenes.pgm')}</Badge>
          </span>
        {:else if preview}
          <span title={t('scenes.previewHint')}><Badge>{t('scenes.pvw')}</Badge></span>
        {:else}
          <span class="key">{sceneShortcut(hotkeys, scene.id)}</span>
        {/if}
        <Menu label={t('scenes.menu')} icon={EllipsisVertical} items={menuItems(scene)} />
      </li>
    {/each}
  </ul>
</Dock>

<style>
  .link {
    margin-right: -4px;
  }

  .link :global(.icon) {
    width: 28px;
    height: 28px;
  }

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
    gap: 2px;
    height: 36px;
    padding: 0 6px 0 var(--space-xs);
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
    font-weight: 500;
  }

  .row.preview {
    border-color: color-mix(in srgb, var(--color-preview) 50%, transparent);
    background: var(--color-preview-subtle);
    color: var(--color-text-primary);
    font-weight: 500;
  }

  /* The name keeps the room: the badge and the menu are as narrow as they can be. */
  .row :global(.badge) {
    padding: 0 3px;
    border-radius: 4px;
    font-size: 9px;
  }

  .row :global(.badge.accent) {
    background: color-mix(in srgb, var(--color-accent-default) 18%, transparent);
  }

  .row :global(.trigger) {
    width: 12px;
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
    letter-spacing: -0.02em;
    text-align: left;
    cursor: pointer;
  }

  .rename {
    display: flex;
    flex: 1;
    min-width: 0;
    height: 100%;
  }

  .row.renaming {
    border-color: var(--color-accent-default);
  }

  .row.renaming :global(.field) {
    width: 100%;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: none;
    border-radius: 0;
    background: none;
    font: inherit;
    letter-spacing: -0.02em;
    outline: none;
  }

  .key {
    font: var(--text-mono-small);
    color: var(--color-text-tertiary);
  }
</style>
