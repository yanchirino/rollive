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
  import { editedSceneId } from './editedSceneId';
  import { cssColor } from '../canvas/cssColor';
  import { previewLayer, syncLayers } from '../canvas/previewLayers';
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
  const edited = $derived(
    collection.scenes.find((s) => s.id === editedSceneId(collection, studio.studioMode)),
  );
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
</script>

<svelte:window onresize={syncLayers} />

<div class="shell" class:full={!hasSidePanel(setup.kind)}>
  <Header />
  <Rail />
  <main class="center">
    <section class="stage" use:previewLayer={() => ({ type: 'fill', rgba: cssColor(STAGE_TOKEN) })}>
      <div class="toolbar">
        <ZoomSelect />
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
            {#if studio.studioMode}<Icon icon={Square} />{t('studio.toBasic')}{:else}<Icon
                icon={Columns2}
              />{t('studio.toStudio')}{/if}
          </Button>
        </Tooltip>
      </div>
      <div class="canvases">
        {#snippet overlay()}
          {#if edited}<TransformOverlay scene={edited} {collection} {canvas} />{/if}
        {/snippet}
        {#if studio.studioMode}
          <CanvasView
            tone="preview"
            label={t('studio.preview')}
            {zoom}
            menu={() => previewMenu({ type: 'preview' })}
            disabled={!previewDisplay.enabled}
            children={overlay}
          />
          <TBar cued={collection.preview !== null && collection.preview !== collection.program} />
        {/if}
        <CanvasView
          tone="program"
          onAir={recording.active || streaming.active}
          label={t('studio.program')}
          menu={() =>
            studio.studioMode
              ? projectorTargets({ type: 'program' })
              : previewMenu({ type: 'program' })}
          zoom={studio.studioMode ? undefined : zoom}
          disabled={!studio.studioMode && !previewDisplay.enabled}
          children={studio.studioMode ? undefined : overlay}
        />
      </div>
      <TransitionBar transitions={setup.transitions} {collection} studioMode={studio.studioMode} />
    </section>
    <div class="docks">
      <ScenesPanel {collection} />
      {#if edited}<SourcesPanel scene={edited} {collection} {canvas} onadd={onaddsource} />{/if}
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

  .stage {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    gap: var(--space-lg);
    min-height: 0;
    padding: var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
  }

  .toolbar {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-sm);
  }

  .canvases {
    display: flex;
    flex: 1;
    gap: var(--space-xl);
    min-height: 0;
    container-type: size;
  }

  .docks {
    display: grid;
    flex: 0 0 280px;
    grid-template-columns: 240px 316px 1fr;
    gap: var(--space-md);
    min-height: 0;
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
