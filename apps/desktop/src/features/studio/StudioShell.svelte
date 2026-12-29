<script lang="ts">
  import {
    Columns2,
    LayoutGrid,
    MessageSquare,
    Projector,
    Radio,
    Square,
    Users,
  } from '@lucide/svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import CanvasView from '../canvas/CanvasView.svelte';
  import { previewDisplay } from '../canvas/previewDisplay.svelte';
  import TransitionsPanel from '../transition/TransitionsPanel.svelte';
  import TBar from '../transition/TBar.svelte';
  import ScenesPanel from '../scenes/ScenesPanel.svelte';
  import SourcesPanel from '../sources/SourcesPanel.svelte';
  import MixerPanel from '../mixer/MixerPanel.svelte';
  import TransformOverlay from '../transform/TransformOverlay.svelte';
  import ZoomButtons from '../canvas/zoom/ZoomButtons.svelte';
  import ZoomSelect from '../canvas/zoom/ZoomSelect.svelte';
  import { zoomShortcut } from '../canvas/zoom/zoomShortcut';
  import { isStreaming, supportsGuests } from '../setups/setupKinds';
  import GuestChatPanel from '../guests/GuestChatPanel.svelte';
  import GuestsPanel from '../guests/GuestsPanel.svelte';
  import ChatPanel from '../chat/ChatPanel.svelte';
  import { featuredOnAir } from '../chat/featuredOnAir';
  import DestinationsPanel from '../streaming/DestinationsPanel.svelte';
  import Header from './Header.svelte';
  import { recording } from '../recording/recordingStore.svelte';
  import { prefs } from '../settings/prefs/prefsStore.svelte';
  import { streaming } from '../streaming/streamingStore.svelte';
  import { streamed } from '../streaming/streamed';
  import { SideTab } from './SideTab';
  import { View } from './View';
  import Rail from './Rail.svelte';
  import { canvasSize } from '../scenes/canvasSize';
  import { isCued } from '../transition/isCued';
  import { editedSceneId } from './editedSceneId';
  import { cssColor } from '../canvas/cssColor';
  import { previewLayer, syncLayers } from '../canvas/previewLayers';
  import { StudioCanvas } from './StudioCanvas';
  import { openView, studio, toggleStudioMode } from './studioStore.svelte';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { projectorTargets } from '../projector/projectorMenu';
  import { previewMenu } from '../canvas/previewMenu';
  import { select } from '../transform/selection.svelte';
  import { projectorsMenu } from '../projector/projectorsMenu';

  const STAGE_TOKEN = '--color-bg-surface';
  const CONTROLS = 'button, input, select, label, [role="toolbar"]';

  interface Props {
    setup: Setup;
    onaddsource: () => void;
  }

  let { setup, onaddsource }: Props = $props();

  const collection = $derived(setup.scenes);
  const vertical = $derived(collection.vertical ?? null);
  const mainFormat = $derived(vertical ? StudioCanvas.Main : undefined);
  const sceneOn = (canvas: StudioCanvas) => {
    const id = editedSceneId(collection, studio.studioMode, canvas);
    return collection.scenes.find((s) => s.id === id);
  };
  const edited = $derived(sceneOn(studio.canvas));
  const editsVertical = $derived(vertical !== null && studio.canvas === StudioCanvas.Vertical);
  let sideTab = $state<SideTab>(SideTab.Chat);
  const guestsOn = $derived(setup.guests.enabled && supportsGuests(setup.kind));
  const tabs = $derived([
    ...(isStreaming(setup.kind)
      ? [
          { id: SideTab.Chat, label: 'side.chat' as const, icon: MessageSquare },
          { id: SideTab.Destinations, label: 'side.destinations' as const, icon: Radio },
        ]
      : [{ id: SideTab.GuestChat, label: 'side.chat' as const, icon: MessageSquare }]),
    ...(guestsOn ? [{ id: SideTab.Guests, label: 'side.guests' as const, icon: Users }] : []),
  ]);

  const activeTab = $derived(tabs.some((tab) => tab.id === sideTab) ? sideTab : tabs[0]?.id);
  const canvas = $derived({ width: setup.video.baseWidth, height: setup.video.baseHeight });
  const zoom = $derived({
    view: StudioCanvas.Main,
    canvas,
    output: { width: setup.video.outputWidth, height: setup.video.outputHeight },
  });

  // Studio mode moves the panel to the bottom row, leaving the whole width to the canvases.
  const panel = $derived(isStreaming(setup.kind) || guestsOn);

  const onAir = $derived(recording.active || streaming.active);
  const stageFill = () => ({ type: 'fill', rgba: cssColor(STAGE_TOKEN) }) as const;

  /** Pressing the background around the pictures leaves nothing selected. */
  function deselect(event: PointerEvent) {
    const target = event.target as Element;
    if (event.button === 0 && edited && !target.closest(CONTROLS)) select(edited.id, []);
  }

  function edits(canvas: StudioCanvas) {
    return () => {
      studio.canvas = canvas;
    };
  }
</script>

<svelte:window
  onresize={syncLayers}
  onkeydown={(e) => zoomShortcut(e, vertical ? studio.canvas : StudioCanvas.Main)}
/>

{#snippet sidePanel()}
  <aside class="side" class:card={studio.studioMode}>
    <nav class="tabs" aria-label={t('side.label')}>
      {#each tabs as tab (tab.id)}
        <button
          class="tab"
          class:active={activeTab === tab.id}
          aria-current={activeTab === tab.id}
          onclick={() => (sideTab = tab.id)}
        >
          {#if tab.icon}<Icon icon={tab.icon} size={14} />{/if}{t(tab.label)}
        </button>
      {/each}
    </nav>
    {#if activeTab === SideTab.Chat}
      <ChatPanel
        destinations={streamed(setup, prefs.value?.destinations ?? [])}
        featuredShown={featuredOnAir(setup.scenes)}
      />
    {:else if activeTab === SideTab.Destinations}
      <DestinationsPanel {setup} all={prefs.value?.destinations ?? []} />
    {:else if activeTab === SideTab.GuestChat}
      <GuestChatPanel />
    {:else if activeTab === SideTab.Guests}
      <GuestsPanel settings={setup.guests} />
      <!-- The Chat tab of a broadcast belongs to the platforms; replies there would go public. -->
      {#if isStreaming(setup.kind)}<div class="guest-chat"><GuestChatPanel /></div>{/if}
    {/if}
  </aside>
{/snippet}

<div class="shell" class:full={!panel || studio.studioMode}>
  <Header />
  <Rail />
  <main class="center">
    <div
      class="stages"
      class:split={vertical}
      class:studio={studio.studioMode}
      role="presentation"
      onpointerdown={deselect}
    >
      <section class="stage" use:previewLayer={stageFill}>
        <div class="toolbar">
          {#if !studio.studioMode}<ZoomSelect />{/if}
          <IconButton
            icon={LayoutGrid}
            label={t('multiview.title')}
            hint={t('multiview.hint')}
            placement={TooltipPlacement.Below}
            onclick={() => openView(View.Multiview)}
          />
          <IconButton
            icon={Projector}
            label={t('projector.title')}
            hint={t('projector.hint')}
            placement={TooltipPlacement.Below}
            onclick={(e) => openContextMenu(e, projectorsMenu(collection))}
          />
          <Tooltip
            text={studio.studioMode ? t('studio.toBasic') : t('studio.toStudio')}
            hint={studio.studioMode ? t('studio.toBasicHint') : t('studio.toStudioHint')}
            placement={TooltipPlacement.Below}
          >
            <Button onclick={toggleStudioMode}>
              <Icon icon={studio.studioMode ? Square : Columns2} size={14} />
              {t(studio.studioMode ? 'studio.toBasic' : 'studio.toStudio')}
            </Button>
          </Tooltip>
        </div>
        <div class="canvases" role="presentation" onpointerdowncapture={edits(StudioCanvas.Main)}>
          {#snippet overlay()}
            {@const scene = sceneOn(StudioCanvas.Main)}
            {#if scene}<TransformOverlay {scene} {collection} {canvas} />{/if}
          {/snippet}
          {#if studio.studioMode}
            <CanvasView
              tone="preview"
              label={t('studio.preview')}
              format={mainFormat}
              {zoom}
              menu={() => previewMenu({ type: 'preview' })}
              disabled={!previewDisplay.enabled}
              children={overlay}
            >
              {#snippet header()}<ZoomSelect />{/snippet}
            </CanvasView>
            <TBar cued={isCued(collection)} />
          {/if}
          <CanvasView
            tone="program"
            {onAir}
            label={t('studio.program')}
            format={mainFormat}
            menu={() =>
              studio.studioMode
                ? projectorTargets({ type: 'program' })
                : previewMenu({ type: 'program' })}
            zoom={studio.studioMode ? undefined : zoom}
            dimmed={editsVertical && !studio.studioMode}
            disabled={!studio.studioMode && !previewDisplay.enabled}
            children={studio.studioMode ? undefined : overlay}
          />
        </div>
        {#if previewDisplay.enabled}
          <div class="zoom"><ZoomButtons canvas={StudioCanvas.Main} /></div>
        {/if}
      </section>
      {#if vertical}
        {@const ratio = vertical.width / vertical.height}
        {@const verticalZoom = { view: StudioCanvas.Vertical, canvas: vertical, output: vertical }}
        <section class="stage" aria-label={t('studio.vertical')} use:previewLayer={stageFill}>
          <div
            class="canvases"
            role="presentation"
            onpointerdowncapture={edits(StudioCanvas.Vertical)}
          >
            {#snippet verticalOverlay()}
              {@const scene = sceneOn(StudioCanvas.Vertical)}
              {#if scene}<TransformOverlay
                  {scene}
                  {collection}
                  canvas={vertical}
                  view={StudioCanvas.Vertical}
                />{/if}
            {/snippet}
            {#if studio.studioMode}
              <CanvasView
                tone="preview"
                layer="verticalPreview"
                label={t('studio.preview')}
                format={StudioCanvas.Vertical}
                {ratio}
                zoom={verticalZoom}
                menu={() => previewMenu()}
                disabled={!previewDisplay.enabled}
                children={verticalOverlay}
              />
            {/if}
            <CanvasView
              tone="program"
              layer="vertical"
              {onAir}
              label={t('studio.program')}
              format={StudioCanvas.Vertical}
              {ratio}
              zoom={studio.studioMode ? undefined : verticalZoom}
              menu={studio.studioMode ? undefined : () => previewMenu()}
              dimmed={!editsVertical && !studio.studioMode}
              disabled={!studio.studioMode && !previewDisplay.enabled}
              children={studio.studioMode ? undefined : verticalOverlay}
            />
          </div>
          {#if previewDisplay.enabled}
            <div class="zoom"><ZoomButtons canvas={StudioCanvas.Vertical} /></div>
          {/if}
        </section>
      {/if}
    </div>
    <div
      class="docks"
      class:split={vertical}
      class:studio={studio.studioMode}
      class:paneled={panel && studio.studioMode}
    >
      <ScenesPanel {collection} hotkeys={setup.hotkeys} />
      {#if vertical}<ScenesPanel
          {collection}
          canvas={StudioCanvas.Vertical}
          hotkeys={setup.hotkeys}
        />{/if}
      {#if edited}
        <SourcesPanel
          scene={edited}
          {collection}
          canvas={canvasSize(setup, edited.id)}
          format={vertical ? t(editsVertical ? 'canvas.vertical' : 'canvas.main') : undefined}
          onadd={onaddsource}
        />
      {/if}
      <div class="mixing">
        <MixerPanel {setup} />
        <TransitionsPanel
          transitions={setup.transitions}
          {collection}
          studioMode={studio.studioMode}
        />
      </div>
      {#if panel && studio.studioMode}{@render sidePanel()}{/if}
    </div>
  </main>
  {#if panel && !studio.studioMode}{@render sidePanel()}{/if}
</div>

<style>
  .guest-chat {
    display: flex;
    flex: 1;
    min-height: 0;
    border-top: 1px solid var(--color-border-subtle);
  }

  .shell {
    display: grid;
    grid-template: 'header header header' 52px 'rail center side' 1fr / 56px 1fr 320px;
    height: 100vh;
  }

  .shell.full {
    grid-template: 'header header' 52px 'rail center' 1fr / 56px 1fr;
  }

  .shell > :global(header) {
    grid-area: header;
  }

  .center {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    min-width: 0;
    min-height: 0;
    padding: var(--space-lg);
  }

  .stages {
    display: grid;
    flex: 1 1 0;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-md);
    min-height: 0;
  }

  .stages.studio {
    flex-grow: 425;
  }

  .stages.split {
    grid-template-columns: minmax(0, 754fr) minmax(0, 266fr);
  }

  .stages.split.studio {
    flex-grow: 332;
    grid-template-columns: minmax(0, 1007fr) minmax(0, 333fr);
  }

  .stage {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    min-width: 0;
    min-height: 0;
    padding: var(--space-sm) var(--space-lg) var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
  }

  .toolbar {
    position: absolute;
    top: var(--space-sm);
    right: var(--space-lg);
    z-index: 1;
    display: flex;
    gap: 6px;
  }

  .toolbar :global(button),
  .canvases :global(figcaption select),
  .toolbar :global(select) {
    height: 28px;
  }

  .toolbar :global(.btn) {
    gap: 6px;
    padding: 0 var(--space-sm);
    font: var(--text-body-strong);
  }

  .toolbar :global(button.icon) {
    width: 28px;
  }

  .zoom {
    position: absolute;
    right: 0;
    bottom: var(--space-xl);
    left: 0;
    display: flex;
    justify-content: center;
    opacity: 0;
    transition: opacity 120ms;
    pointer-events: none;
  }

  .zoom > :global(*) {
    pointer-events: auto;
  }

  /* In studio mode only the preview, the left half, is magnified. */
  .studio .zoom {
    right: 50%;
  }

  .zoom:focus-within,
  .stage:hover .zoom {
    opacity: 1;
  }

  .canvases {
    --caption-height: 40px;
    --tbar-length: min(100cqh - var(--caption-height), (50cqw - 22px) * 9 / 16);

    display: flex;
    flex: 1;
    gap: var(--space-sm);
    min-height: 0;
    container-type: size;
  }

  .docks {
    display: grid;
    flex: 0 0 320px;
    grid-template-columns: minmax(0, 220fr) minmax(0, 236fr) minmax(0, 552fr);
    gap: var(--space-md);
    min-height: 0;
  }

  .docks.split {
    grid-template-columns: minmax(0, 200fr) minmax(0, 200fr) minmax(0, 236fr) minmax(0, 360fr);
  }

  .docks.studio {
    flex: 379 1 0;
  }

  .docks.split.studio {
    flex: 460 1 0;
  }

  .docks.paneled {
    grid-template-columns:
      minmax(0, 236fr) minmax(0, 236fr) minmax(0, 552fr)
      minmax(260px, 292fr);
  }

  .docks.split.paneled {
    grid-template-columns:
      minmax(148px, 200fr) minmax(148px, 200fr) minmax(0, 252fr) minmax(304px, 360fr)
      minmax(260px, 292fr);
  }

  .mixing {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    min-width: 0;
    min-height: 0;
  }

  .mixing > :global(.dock) {
    flex: 1 1 0;
  }

  .side {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-left: 1px solid var(--color-border-subtle);
    background: var(--color-bg-surface);
  }

  .side.card {
    min-width: 0;
    overflow: hidden;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
  }

  .tabs {
    display: flex;
    flex: none;
    gap: var(--space-xl);
    height: 44px;
    padding: 0 var(--space-lg);
    border-bottom: 1px solid var(--color-border-subtle);
  }

  .tab {
    display: inline-flex;
    padding: 0;
    border: none;
    background: none;
    cursor: pointer;
    align-items: center;
    gap: 6px;
    color: var(--color-text-tertiary);
    font: var(--text-body-strong);
  }

  .tab:focus-visible {
    outline-offset: -2px;
  }

  .tab.active {
    border-bottom: 2px solid var(--color-accent-default);
    color: var(--color-text-primary);
  }
</style>
