<script lang="ts">
  import {
    Columns2,
    LayoutGrid,
    Link2,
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
  import TransitionBar from '../transition/TransitionBar.svelte';
  import TBar from '../transition/TBar.svelte';
  import ScenesPanel from '../scenes/ScenesPanel.svelte';
  import SourcesPanel from '../sources/SourcesPanel.svelte';
  import MixerPanel from '../mixer/MixerPanel.svelte';
  import TransformOverlay from '../transform/TransformOverlay.svelte';
  import ZoomSelect from '../canvas/zoom/ZoomSelect.svelte';
  import { hasSidePanel, isStreaming } from '../setups/setupKinds';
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
  import { applySceneCommand } from '../setups/setupStore.svelte';
  import { editedSceneId } from './editedSceneId';
  import { cssColor } from '../canvas/cssColor';
  import { previewLayer, syncLayers } from '../canvas/previewLayers';
  import { StudioCanvas } from './StudioCanvas';
  import { openView, studio, toggleStudioMode } from './studioStore.svelte';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { projectorTargets } from '../projector/projectorMenu';
  import { previewMenu } from '../canvas/previewMenu';
  import { projectorsMenu } from '../projector/projectorsMenu';

  const STAGE_TOKEN = '--color-bg-surface';

  interface Props {
    setup: Setup;
    onaddsource: () => void;
  }

  let { setup, onaddsource }: Props = $props();

  const collection = $derived(setup.scenes);
  const vertical = $derived(collection.vertical ?? null);
  const sceneOn = (canvas: StudioCanvas) => {
    const id = editedSceneId(collection, studio.studioMode, canvas);
    return collection.scenes.find((s) => s.id === id);
  };
  const edited = $derived(sceneOn(studio.canvas));
  const editsVertical = $derived(vertical !== null && studio.canvas === StudioCanvas.Vertical);
  let sideTab = $state<SideTab>(SideTab.Chat);
  const guestsOn = $derived(setup.guests.enabled && hasSidePanel(setup.kind));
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
    canvas,
    output: { width: setup.video.outputWidth, height: setup.video.outputHeight },
  });

  const onAir = $derived(recording.active || streaming.active);
  const stageFill = () => ({ type: 'fill', rgba: cssColor(STAGE_TOKEN) }) as const;

  function edits(canvas: StudioCanvas) {
    return () => {
      studio.canvas = canvas;
    };
  }
</script>

<svelte:window onresize={syncLayers} />

<div class="shell" class:full={!hasSidePanel(setup.kind)}>
  <Header />
  <Rail />
  <main class="center">
    <div class="stages" class:split={vertical} class:studio={studio.studioMode}>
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
          {#if !(vertical && studio.studioMode)}
            <IconButton
              icon={Projector}
              label={t('projector.title')}
              hint={t('projector.hint')}
              placement={TooltipPlacement.Below}
              onclick={(e) => openContextMenu(e, projectorsMenu(collection))}
            />
          {/if}
          <Tooltip
            text={studio.studioMode ? t('studio.toBasic') : t('studio.toStudio')}
            hint={studio.studioMode ? t('studio.toBasicHint') : t('studio.toStudioHint')}
            placement={TooltipPlacement.Below}
          >
            <Button onclick={toggleStudioMode}>
              <Icon icon={studio.studioMode ? Square : Columns2} size={14} />
              <span class="mode">
                {t(studio.studioMode ? 'studio.toBasic' : 'studio.toStudio')}
              </span>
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
        <TransitionBar
          transitions={setup.transitions}
          {collection}
          studioMode={studio.studioMode}
        />
      </section>
      {#if vertical}
        {@const ratio = vertical.width / vertical.height}
        <section class="stage" aria-label={t('studio.vertical')} use:previewLayer={stageFill}>
          <div class="toolbar">
            <IconButton
              icon={Link2}
              label={t(vertical.linked ? 'studio.unlink' : 'studio.link')}
              placement={TooltipPlacement.Below}
              active={vertical.linked}
              onclick={() => applySceneCommand({ op: 'linkVertical', linked: !vertical.linked })}
            />
          </div>
          <div
            class="canvases"
            role="presentation"
            onpointerdowncapture={edits(StudioCanvas.Vertical)}
          >
            {#snippet verticalOverlay()}
              {@const scene = sceneOn(StudioCanvas.Vertical)}
              {#if scene}<TransformOverlay {scene} {collection} canvas={vertical} />{/if}
            {/snippet}
            {#if studio.studioMode}
              <CanvasView
                tone="preview"
                layer="verticalPreview"
                label={t('studio.preview')}
                {ratio}
                menu={() => previewMenu()}
                disabled={!previewDisplay.enabled}
                children={verticalOverlay}
              />
            {/if}
            <CanvasView
              tone="program"
              layer="vertical"
              {onAir}
              label={t('studio.vertical')}
              {ratio}
              menu={studio.studioMode ? undefined : () => previewMenu()}
              dimmed={!editsVertical && !studio.studioMode}
              disabled={!studio.studioMode && !previewDisplay.enabled}
              children={studio.studioMode ? undefined : verticalOverlay}
            />
          </div>
        </section>
      {/if}
    </div>
    <div class="docks" class:split={vertical} class:studio={studio.studioMode}>
      <ScenesPanel {collection} />
      {#if vertical}<ScenesPanel {collection} canvas={StudioCanvas.Vertical} />{/if}
      {#if edited}
        <SourcesPanel
          scene={edited}
          {collection}
          canvas={canvasSize(setup, edited.id)}
          format={vertical ? t(editsVertical ? 'canvas.vertical' : 'canvas.main') : undefined}
          onadd={onaddsource}
        />
      {/if}
      <MixerPanel {setup} />
    </div>
  </main>
  {#if hasSidePanel(setup.kind)}<aside class="side">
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
    </aside>{/if}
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
    flex-grow: 413;
  }

  .stages.split {
    grid-template-columns: minmax(0, 750fr) minmax(0, 270fr);
  }

  .stages.split.studio {
    flex-grow: 368;
    grid-template-columns: minmax(0, 636fr) minmax(0, 384fr);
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

  /* The program is too narrow there for its label and the whole button. */
  @media (width < 1440px) {
    .split.studio .mode {
      position: absolute;
      overflow: hidden;
      width: 1px;
      height: 1px;
      clip-path: inset(50%);
    }
  }

  .toolbar :global(button.icon) {
    width: 28px;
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
    flex: 0 0 280px;
    grid-template-columns: 240px 316px minmax(0, 1fr);
    gap: var(--space-md);
    min-height: 0;
  }

  .docks.split {
    grid-template-columns: minmax(0, 200fr) minmax(0, 200fr) minmax(0, 272fr) minmax(0, 324fr);
  }

  .docks.studio {
    flex: 390 1 0;
  }

  .docks.split.studio {
    flex-grow: 436;
  }

  .side {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-left: 1px solid var(--color-border-subtle);
    background: var(--color-bg-surface);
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

  .tab.active {
    border-bottom: 2px solid var(--color-accent-default);
    color: var(--color-text-primary);
  }
</style>
