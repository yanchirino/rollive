<script lang="ts">
  import { onMount } from 'svelte';
  import ContextMenu from './shared/ui/ContextMenu.svelte';
  import { historyShortcut } from './features/history/historyShortcut';
  import AddSourceDialog from './features/sources/add/AddSourceDialog.svelte';
  import WizardWindow from './features/wizard/WizardWindow.svelte';
  import StatsWindow from './features/stats/StatsWindow.svelte';
  import SettingsWindow from './features/settings/SettingsWindow.svelte';
  import RecordingsView from './features/recordings/RecordingsView.svelte';
  import SetupsManager from './features/setups/SetupsManager.svelte';
  import { editedSceneId } from './features/studio/editedSceneId';
  import { loadSetups, setups, watchSetup } from './features/setups/setupStore.svelte';
  import { watchLevels } from './features/mixer/levels.svelte';
  import { watchRecording } from './features/recording/recordingStore.svelte';
  import { watchStreaming } from './features/streaming/streamingStore.svelte';
  import { syncGuestServer, watchGuests } from './features/guests/guestsStore.svelte';
  import { watchGuestChat } from './features/guests/guestChatStore.svelte';
  import { watchChat } from './features/chat/chatStore.svelte';
  import { watchFeatured } from './features/chat/featuredStore.svelte';
  import { loadOAuthPlatforms } from './features/streaming/accountStore.svelte';
  import { watchSourceSizes } from './features/sources/size/sourceSizes';
  import { watchStoppedCaptures } from './features/sources/capture/stoppedCaptures.svelte';
  import { watchScreenDenied } from './features/sources/capture/screenDenied.svelte';
  import { watchCaptureAudioSources } from './features/sources/capture/captureAudioSources.svelte';
  import { watchMediaStatuses } from './features/sources/playback/mediaStatuses.svelte';
  import { loadNvidiaAudio } from './features/sources/properties/nvidiaAudio.svelte';
  import { loadAvailableFilters } from './features/sources/properties/availableFilters.svelte';
  import { loadExtensions } from './features/extensions/extensionsStore.svelte';
  import { loadMonitors } from './features/projector/projectorMonitors.svelte';
  import { watchTransitionState } from './features/transition/transitionState.svelte';
  import { watchUnreadableTransitions } from './features/transition/unreadableTransitions.svelte';
  import TransitionsWindow from './features/transition/TransitionsWindow.svelte';
  import SceneTransitionDialog from './features/transition/SceneTransitionDialog.svelte';
  import { sceneTransitionDialog } from './features/transition/sceneTransitionState.svelte';
  import EmptyState from './features/studio/EmptyState.svelte';
  import StudioShell from './features/studio/StudioShell.svelte';
  import Multiview from './features/multiview/Multiview.svelte';
  import CreateSceneDialog from './features/scenes/create/CreateSceneDialog.svelte';
  import MixerWindow from './features/mixer/window/MixerWindow.svelte';
  import AdvancedAudioWindow from './features/mixer/advanced/AdvancedAudioWindow.svelte';
  import SourcePropertiesWindow from './features/sources/properties/SourcePropertiesWindow.svelte';
  import { View } from './features/studio/View';
  import ItemTransitionDialog from './features/itemTransition/ItemTransitionDialog.svelte';
  import { itemTransitionDialog } from './features/itemTransition/itemTransitionState.svelte';
  import { closeView, openView, studio } from './features/studio/studioStore.svelte';
  import { loadPrefs, prefs } from './features/settings/prefs/prefsStore.svelte';
  import UpdateWindow from './features/updates/UpdateWindow.svelte';
  import { updates, watchUpdates } from './features/updates/updateStore.svelte';
  import { appHotkey, bindGlobalHotkeys } from './features/hotkeys/bindHotkeys';
  import { runHotkeys } from './features/hotkeys/runHotkey';
  import type { HotkeyTarget } from './shared/bindings/HotkeyTarget';

  function run(targets: HotkeyTarget[]) {
    if (setups.active) void runHotkeys(targets, setups.active);
  }

  function onkeydown(event: KeyboardEvent) {
    if (historyShortcut(event) || !setups.active) return;
    appHotkey(event, setups.active.hotkeys, run);
  }

  $effect(() => {
    void bindGlobalHotkeys(setups.active?.hotkeys ?? [], run);
  });

  onMount(() => {
    const stopUpdates = loadPrefs().then(() =>
      watchUpdates(() => prefs.value?.updates.autoCheck ?? false),
    );
    void loadSetups().then((hasActive) => {
      if (!hasActive) openView(View.Setups);
    });
    const stopGuestServer = syncGuestServer();
    void loadNvidiaAudio();
    void loadAvailableFilters();
    void loadExtensions();
    void loadMonitors();
    void loadOAuthPlatforms();
    const subscriptions = [
      watchLevels(),
      watchRecording(),
      watchStreaming(),
      watchChat(),
      watchFeatured(),
      watchGuests(),
      watchGuestChat(),
      watchSetup(),
      watchSourceSizes(),
      watchStoppedCaptures(),
      watchScreenDenied(),
      watchCaptureAudioSources(),
      watchMediaStatuses(),
      watchTransitionState(),
      watchUnreadableTransitions(),
    ];
    return () => {
      stopGuestServer();
      void stopUpdates.then((stop) => stop());
      for (const subscription of subscriptions) void subscription.then((stop) => stop());
    };
  });
</script>

<svelte:window {onkeydown} />

{#if setups.active && studio.view === View.Multiview}
  <Multiview setup={setups.active} onclose={closeView} />
{:else if setups.active}
  <StudioShell setup={setups.active} onaddsource={() => openView(View.AddSource)} />
{:else}
  <EmptyState />
{/if}

{#if sceneTransitionDialog.scene && setups.active}
  <SceneTransitionDialog setup={setups.active} />
{/if}

{#if itemTransitionDialog.open && setups.active}
  {#key itemTransitionDialog.open}<ItemTransitionDialog setup={setups.active} />{/key}
{/if}

{#if studio.view === View.Setups}
  <SetupsManager onclose={closeView} />
{:else if studio.view === View.Settings && setups.active}
  <SettingsWindow setup={setups.active} onclose={closeView} />
{:else if studio.view === View.Wizard && setups.active}
  <WizardWindow setup={setups.active} onclose={closeView} />
{:else if studio.view === View.Stats && setups.active}
  <StatsWindow setup={setups.active} onclose={closeView} />
{:else if studio.view === View.SourceProperties && setups.active}
  <SourcePropertiesWindow
    setup={setups.active}
    scene={studio.propertiesScene}
    item={studio.propertiesItem}
    initialTab={studio.propertiesTab}
    onclose={closeView}
  />
{:else if studio.view === View.CreateScene && setups.active}
  <CreateSceneDialog setup={setups.active} onclose={closeView} />
{:else if studio.view === View.Mixer && setups.active}
  <MixerWindow setup={setups.active} onclose={closeView} />
{:else if studio.view === View.AdvancedAudio && setups.active}
  <AdvancedAudioWindow setup={setups.active} onclose={closeView} />
{:else if studio.view === View.Transitions && setups.active}
  <TransitionsWindow setup={setups.active} onclose={closeView} />
{:else if studio.view === View.Recordings}
  <RecordingsView onclose={closeView} />
{:else if studio.view === View.AddSource && setups.active}
  {@const collection = setups.active.scenes}
  {@const target = collection.scenes.find(
    (s) => s.id === editedSceneId(collection, studio.studioMode, studio.canvas),
  )}
  {#if target}<AddSourceDialog {collection} {target} onclose={closeView} />{/if}
{/if}

{#if updates.confirming && updates.ready}
  <UpdateWindow update={updates.ready} />
{/if}

<ContextMenu />
