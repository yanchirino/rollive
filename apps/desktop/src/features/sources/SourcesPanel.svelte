<script lang="ts">
  import {
    ChevronDown,
    ChevronRight,
    Eye,
    EyeOff,
    Folder,
    Inbox,
    Layers,
    Lock,
    LockOpen,
  } from '@lucide/svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import Dock from '$src/shared/ui/Dock.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { reorderable } from '$src/shared/ui/reorder';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { controlKey } from '$src/shared/platform/controlKey';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import type { SceneItem } from '$src/shared/bindings/SceneItem';
  import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import { applySceneCommand } from '../setups/setupStore.svelte';
  import { openProperties } from '../studio/studioStore.svelte';
  import type { Size } from '../transform/Size';
  import { select, selectedIn, toggleSelected } from '../transform/selection.svelte';
  import { itemMenuItems } from './menu/itemMenuItems';
  import PlaybackStrip from './playback/PlaybackStrip.svelte';
  import { playableKind } from './playback/PlayableKind';
  import { sourceIcon } from './sourceIcon';
  import { hasVideo } from './properties/hasVideo';
  import { sourceMenuItems } from './sourceMenuItems';

  interface Props {
    scene: Scene;
    collection: SceneCollection;
    canvas: Size;
    onadd: () => void;
  }

  let { scene, collection, canvas, onadd }: Props = $props();
  const collapsed = new SvelteSet<SceneItemId>();
  let anchor = $state<SceneItemId | null>(null);

  // Items are stored bottom-to-top; the panel lists the topmost first.
  const topFirst = (of: Scene) => [...of.items].reverse();
  const rows = $derived(topFirst(scene));
  const sourceOf = (item: SceneItem) => collection.sources.find((s) => s.id === item.source);
  const visual = (item: SceneItem) => {
    const kind = sourceOf(item)?.kind;
    return !kind || hasVideo(kind);
  };
  const groupScene = (item: SceneItem) => {
    const kind = sourceOf(item)?.kind;
    return kind?.type === 'group' ? collection.scenes.find((s) => s.id === kind.scene) : undefined;
  };

  const playing = $derived.by(() => {
    const ids = selectedIn(scene.id);
    if (ids.length !== 1) return null;
    const source = collection.sources.find(
      (s) => s.id === scene.items.find((i) => i.id === ids[0])?.source,
    );
    const kind = source && playableKind(source.kind);
    return source && kind ? { source: source.id, kind } : null;
  });

  function move(fromRow: number, toRow: number) {
    const moved = rows[fromRow];
    if (!moved) return;
    return applySceneCommand({
      op: 'moveItem',
      scene: scene.id,
      item: moved.id,
      to: rows.length - 1 - toRow,
    });
  }

  /** Control toggles one row, Shift selects the run from the last clicked row. */
  function pick(event: MouseEvent, owner: Scene, item: SceneItem) {
    if (controlKey(event)) {
      toggleSelected(owner.id, item.id);
    } else if (event.shiftKey && anchor) {
      const listed = topFirst(owner).map((i) => i.id);
      const ends = [listed.indexOf(anchor), listed.indexOf(item.id)];
      const [from, to] = [Math.min(...ends), Math.max(...ends)];
      select(owner.id, from < 0 ? [item.id] : listed.slice(from, to + 1));
      return;
    } else {
      select(owner.id, [item.id]);
    }
    anchor = item.id;
  }

  function menu(event: MouseEvent, owner: Scene, item: SceneItem) {
    if (!selectedIn(owner.id).includes(item.id)) select(owner.id, [item.id]);
    openContextMenu(event, itemMenuItems({ collection, scene: owner, item, canvas }));
  }

  function toggleCollapsed(item: SceneItemId) {
    if (collapsed.has(item)) collapsed.delete(item);
    else collapsed.add(item);
  }
</script>

{#snippet row(owner: Scene, item: SceneItem, nested: boolean)}
  {@const source = sourceOf(item)}
  {@const group = groupScene(item)}
  <div
    class="row"
    class:nested
    class:selected={selectedIn(owner.id).includes(item.id)}
    role="none"
    oncontextmenu={(e) => menu(e, owner, item)}
  >
    {#if group}
      <button
        class="toggle"
        aria-label={t(collapsed.has(item.id) ? 'sources.expand' : 'sources.collapse')}
        aria-expanded={!collapsed.has(item.id)}
        onclick={() => toggleCollapsed(item.id)}
      >
        <Icon icon={collapsed.has(item.id) ? ChevronRight : ChevronDown} size={14} />
      </button>
      <Icon icon={Folder} />
    {:else if source}<Icon icon={sourceIcon(source.kind)} />{/if}
    <button
      class="name"
      class:hidden={!item.visible}
      class:strong={group}
      title={t('sources.propertiesHint')}
      aria-pressed={selectedIn(owner.id).includes(item.id)}
      onclick={(e) => pick(e, owner, item)}
      ondblclick={() => openProperties(owner.id, item.id)}
    >
      {source?.name}
    </button>
    <button
      class="toggle"
      aria-label={t('sources.toggleVisible')}
      aria-pressed={item.visible}
      onclick={() =>
        applySceneCommand({
          op: 'setVisible',
          scene: owner.id,
          item: item.id,
          visible: !item.visible,
        })}
    >
      <Icon icon={item.visible ? Eye : EyeOff} size={14} />
    </button>
    <button
      class="toggle"
      aria-label={t('sources.toggleLock')}
      aria-pressed={item.locked}
      onclick={() =>
        applySceneCommand({
          op: 'setLocked',
          scene: owner.id,
          item: item.id,
          locked: !item.locked,
        })}
    >
      <Icon icon={item.locked ? Lock : LockOpen} size={14} />
    </button>
    <Menu
      label={t('sources.menu')}
      items={sourceMenuItems(owner.id, item.id, owner.items, visual(item))}
    />
  </div>
{/snippet}

<Dock
  title={t('sources.titleOf', { scene: scene.name })}
  icon={Layers}
  actionLabel={t('sources.add')}
  onaction={onadd}
>
  <ul>
    {#each rows as item, index (item.id)}
      {@const group = groupScene(item)}
      <li use:reorderable={{ index, onmove: move }}>
        {@render row(scene, item, false)}
        {#if group && !collapsed.has(item.id)}
          <ul>
            {#each topFirst(group) as child (child.id)}
              <li>{@render row(group, child, true)}</li>
            {:else}
              <li class="empty"><Icon icon={Inbox} size={14} />{t('sources.emptyGroup')}</li>
            {/each}
          </ul>
        {/if}
      </li>
    {/each}
  </ul>
  {#if playing}
    {#key playing.source}<PlaybackStrip source={playing.source} kind={playing.kind} />{/key}
  {/if}
</Dock>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row,
  .empty {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    height: 38px;
    padding: 0 var(--space-sm) 0 var(--space-md);
    border: 1px solid transparent;
    border-radius: var(--radius-md);
    color: var(--color-text-secondary);
    cursor: grab;
  }

  .nested,
  .empty {
    padding-left: calc(var(--space-md) + var(--space-xl));
  }

  .empty {
    color: var(--color-text-tertiary);
    font: var(--text-label);
    cursor: default;
  }

  .row:hover {
    background: var(--color-bg-hover);
  }

  .row.selected {
    border-color: var(--color-accent-default);
    background: var(--color-accent-subtle);
  }

  .name {
    flex: 1;
    min-width: 0;
    height: 100%;
    overflow: hidden;
    padding: 0;
    border: none;
    background: none;
    color: var(--color-text-primary);
    font: inherit;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: inherit;
  }

  .name.strong {
    font: var(--text-body-strong);
  }

  .name.hidden {
    color: var(--color-text-tertiary);
  }

  .toggle {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-tertiary);
    cursor: pointer;
  }

  .toggle:hover {
    color: var(--color-text-primary);
  }
</style>
