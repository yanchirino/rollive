<script lang="ts">
  import ChatPanel from '../chat/ChatPanel.svelte';
  import { chat } from '../chat/chat.svelte';
  import { devices, hasCamera } from '../devices/devices.svelte';
  import { prefs } from '../devices/prefs';
  import { session } from '../session/session.svelte';
  import SettingsModal from '../settings/SettingsModal.svelte';
  import ControlBar from './ControlBar.svelte';
  import OnAirBadges from './OnAirBadges.svelte';
  import OnAirToast from './OnAirToast.svelte';
  import ProgramStage from './ProgramStage.svelte';
  import SelfView from './SelfView.svelte';

  let program = $state<HTMLVideoElement | null>(null);
  let settings = $state(false);
  // Without the program picture the guest's own tile only helps while their camera is on.
  let showSelf = $derived(session.remoteVideo || (devices.camOn && hasCamera()));
</script>

<main class="studio" class:chatting={chat.open}>
  <section class="stage">
    <ProgramStage bind:element={program} />
    <OnAirBadges />
    <OnAirToast />
    {#if showSelf}<SelfView name={prefs.read().name} />{/if}
  </section>
  {#if chat.open}<ChatPanel />{/if}
  <ControlBar {program} onsettings={() => (settings = true)} />
</main>
{#if settings}<SettingsModal onclose={() => (settings = false)} />{/if}

<style>
  .studio {
    display: grid;
    grid-template-columns: 1fr;
    grid-template-rows: 1fr 104px;
    gap: 0 var(--space-lg);
    height: 100vh;
    padding: var(--space-lg) var(--space-lg) 0;
    box-sizing: border-box;
  }

  .chatting {
    grid-template-columns: 1fr 360px;
  }

  .stage {
    position: relative;
    min-height: 0;
  }

  .studio :global(.bar) {
    grid-column: 1 / -1;
  }
</style>
