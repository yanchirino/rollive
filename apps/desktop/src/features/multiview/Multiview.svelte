<script lang="ts">
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { LayoutGrid, Maximize, X } from '@lucide/svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import TallyDot from '$src/shared/ui/TallyDot.svelte';
  import { clickOutside } from '$src/shared/ui/clickOutside';
  import { PERCENT } from '$src/shared/units/units';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import type { MultiviewCell } from '$src/shared/bindings/MultiviewCell';
  import type { Scene } from '$src/shared/bindings/Scene';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { cssColor } from '../canvas/cssColor';
  import type { LayerKind } from '$src/shared/bindings/LayerKind';
  import { previewLayer } from '../canvas/previewLayers';
  import { projectorTargets } from '../projector/projectorMenu';
  import { recording } from '../recording/recordingStore.svelte';
  import { streaming } from '../streaming/streamingStore.svelte';
  import { prefs } from '../settings/prefs/prefsStore.svelte';
  import { studio } from '../studio/studioStore.svelte';
  import { selectScene, takeScene } from '../scenes/selectScene';
  import { listedScenes } from '../scenes/listedScenes';
  import { hasDuration } from '../transition/hasDuration';
  import { transitionLabel } from '../transition/transitionLabel';
  import { DEFAULT_MULTIVIEW } from './DEFAULT_MULTIVIEW';
  import { MULTIVIEW_LAYOUTS } from './MULTIVIEW_LAYOUTS';
  import MultiviewOptions from './MultiviewOptions.svelte';
  import SafeAreas from './SafeAreas.svelte';
  import { saveMultiview } from './saveMultiview';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  const SURFACE_TOKEN = '--color-bg-canvas';
  let fullscreen = $state(false);
  let showOptions = $state(false);
  let cells = $state<MultiviewCell[]>([]);
  const options = $derived(prefs.value?.multiview ?? DEFAULT_MULTIVIEW);
  const collection = $derived(setup.scenes);
  const scenes = $derived(listedScenes(collection));
  const onAir = $derived(recording.active || streaming.active);
  const layouts = $derived(labelledOptions(MULTIVIEW_LAYOUTS));
  const transition = $derived.by(() => {
    const { list, current, durationMs } = setup.transitions;
    const chosen = list.find((tr) => tr.id === current);
    if (!chosen) return '';
    const label = transitionLabel(chosen, t);
    return hasDuration(chosen.kind.type)
      ? t('multiview.transition', { kind: label, ms: durationMs })
      : label;
  });
  const sceneName = (id: string | null) => collection.scenes.find((s) => s.id === id)?.name ?? '';
  // Outside studio mode the preview cell shows what is on air, as there is no separate preview.
  const previewKind = $derived<LayerKind>({ type: studio.studioMode ? 'preview' : 'program' });
  const previewScene = $derived(
    sceneName(studio.studioMode ? collection.preview : collection.program),
  );

  $effect(() => {
    const layout = options.layout;
    let current = true;
    void call(Command.MultiviewLayoutCells, { layout }).then((next) => {
      if (current) cells = next;
    });
    return () => {
      current = false;
    };
  });

  const box = (cell: MultiviewCell) =>
    `left:${cell.x * PERCENT}%;top:${cell.y * PERCENT}%;width:${cell.width * PERCENT}%;` +
    `height:${cell.height * PERCENT}%`;

  function switchTo(scene: Scene) {
    if (options.clickToSwitch) void selectScene(scene.id);
  }

  function take(scene: Scene) {
    if (options.clickToSwitch && studio.studioMode && scene.id !== collection.program) {
      void takeScene(scene.id);
    }
  }

  async function setFullscreen(next: boolean) {
    fullscreen = next;
    await getCurrentWindow().setFullscreen(next);
  }

  function close() {
    if (fullscreen) void setFullscreen(false);
    onclose();
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') close();
  }
</script>

<svelte:window {onkeydown} />

<div
  class="multiview"
  role="dialog"
  aria-label={t('multiview.title')}
  use:previewLayer={() => ({ type: 'fill', rgba: cssColor(SURFACE_TOKEN) })}
>
  <div class="stage">
    <div
      class="board"
      role="presentation"
      oncontextmenu={(e) => openContextMenu(e, projectorTargets({ type: 'multiview' }))}
    >
      {#each cells as cell, index (index)}
        {@const tile = cell.tile}
        <div class="cell" style={box(cell)}>
          {#if tile.type === 'preview'}
            <div class="screen preview" use:previewLayer={() => previewKind}>
              {#if options.safeArea}<SafeAreas />{/if}
              {#if options.labels}
                <span class="label strong">
                  <TallyDot tone="preview" />
                  {t('multiview.canvasLabel', { canvas: t('studio.preview'), scene: previewScene })}
                </span>
              {/if}
            </div>
          {:else if tile.type === 'program'}
            <div
              class="screen program"
              class:on-air={onAir}
              use:previewLayer={() => ({ type: 'program' })}
            >
              {#if options.labels}
                <span class="label strong">
                  <TallyDot tone="program" {onAir} />
                  {t('multiview.canvasLabel', {
                    canvas: t('studio.program'),
                    scene: sceneName(collection.program),
                  })}
                </span>
              {/if}
            </div>
          {:else if scenes[tile.index]}
            {@const scene = scenes[tile.index] as Scene}
            {@const name = t('multiview.sceneLabel', { n: tile.index + 1, name: scene.name })}
            <button
              class="screen scene"
              class:program={scene.id === collection.program}
              class:preview={studio.studioMode && scene.id === collection.preview}
              aria-label={name}
              disabled={!options.clickToSwitch}
              onclick={() => switchTo(scene)}
              ondblclick={() => take(scene)}
              use:previewLayer={() => ({ type: 'sceneCanvas', scene: scene.id })}
            >
              {#if options.labels}<span class="label">{name}</span>{/if}
            </button>
          {:else}
            <div class="screen empty"></div>
          {/if}
        </div>
      {/each}
    </div>
  </div>
  <footer>
    <div class="options" use:clickOutside={() => (showOptions = false)}>
      <IconButton
        icon={LayoutGrid}
        label={t('multiview.options')}
        onclick={() => (showOptions = !showOptions)}
      />
      {#if showOptions}
        <div class="popover"><MultiviewOptions {options} /></div>
      {/if}
    </div>
    <Select
      value={options.layout}
      label={t('multiview.layout')}
      options={layouts}
      onchange={(layout) => saveMultiview({ layout })}
    />
    <span class="transition">{transition}</span>
    <IconButton
      icon={Maximize}
      label={t(fullscreen ? 'multiview.exitFullscreen' : 'multiview.fullscreen')}
      onclick={() => setFullscreen(!fullscreen)}
    />
    <IconButton icon={X} label={t('common.close')} onclick={close} />
  </footer>
</div>

<style>
  .multiview {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    padding: var(--space-lg);
  }

  .stage {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: center;
    min-height: 0;
    container-type: size;
  }

  .board {
    position: relative;
    width: min(100%, calc(100cqh * 16 / 9));
    aspect-ratio: 16 / 9;
  }

  .cell {
    position: absolute;
    padding: var(--space-xs);
  }

  .screen {
    position: relative;
    display: block;
    width: 100%;
    height: 100%;
    padding: 0;
    overflow: hidden;
    border: 2px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: none;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .scene:not(:disabled) {
    cursor: pointer;
  }

  .empty {
    background: var(--color-bg-raised);
  }

  .preview {
    border-color: var(--color-preview);
  }

  .program {
    border-color: var(--color-program);
  }

  .on-air {
    border-color: var(--color-live-default);
  }

  .label {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    padding: var(--space-xs) var(--space-sm);
    overflow: hidden;
    background: color-mix(in srgb, var(--color-bg-canvas) 80%, transparent);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .label.strong {
    justify-content: flex-start;
    color: var(--color-text-primary);
    font: var(--text-body-strong);
  }

  .program .label {
    color: var(--color-program);
  }

  .program .label.strong {
    color: var(--color-text-primary);
  }

  footer {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-md);
    background: var(--color-bg-surface);
  }

  .options {
    position: relative;
  }

  .popover {
    position: absolute;
    bottom: calc(100% + var(--space-sm));
    left: 0;
    z-index: 10;
  }

  .transition {
    flex: 1;
    color: var(--color-text-secondary);
    font: var(--text-mono-small);
    text-align: right;
  }
</style>
