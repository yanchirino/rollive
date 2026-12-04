<script lang="ts">
  import { MessageSquare, PhoneOff } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator';
  import Logo from '$src/shared/ui/Logo.svelte';
  import Icon from '$ui/Icon.svelte';
  import { chat, toggleChat } from '../chat/chat.svelte';
  import CamToggle from '../devices/CamToggle.svelte';
  import { DeviceKind } from '../devices/DeviceKind';
  import MicToggle from '../devices/MicToggle.svelte';
  import { devices, hasCamera } from '../devices/devices.svelte';
  import { leave, session } from '../session/session.svelte';
  import Clock from './Clock.svelte';
  import MediaControl from './MediaControl.svelte';
  import MoreMenu from './MoreMenu.svelte';
  import MutedHint from './MutedHint.svelte';

  interface Props {
    program: HTMLVideoElement | null;
    onsettings: () => void;
  }

  let { program, onsettings }: Props = $props();
  let canPip = $derived(document.pictureInPictureEnabled === true && session.remoteVideo);
</script>

<footer class="bar">
  <div class="left">
    <Logo height={28} />
    <Clock />
    {#if session.studio}<span class="studio">{session.studio}</span>{/if}
  </div>
  <div class="center">
    <div class="mic">
      <MediaControl
        menuLabel={t('controls.micMenu')}
        kinds={[DeviceKind.Mic, DeviceKind.Speaker]}
        off={!devices.micOn}
        testAudio
      >
        <MicToggle />
      </MediaControl>
      <MutedHint />
    </div>
    {#if hasCamera()}
      <MediaControl
        menuLabel={t('controls.camMenu')}
        kinds={[DeviceKind.Camera]}
        off={!devices.camOn}
      >
        <CamToggle />
      </MediaControl>
    {/if}
    <MoreMenu {program} {canPip} {onsettings} />
    <button
      class="round off hang-up"
      aria-label={t('controls.hangUp')}
      title={t('controls.hangUp')}
      onclick={leave}
    >
      <Icon icon={PhoneOff} size={20} />
    </button>
  </div>
  <div class="right">
    <button
      class="round chat"
      class:unread={chat.unread}
      aria-label={t('controls.chat')}
      title={t('controls.chat')}
      aria-pressed={chat.open}
      onclick={toggleChat}
    >
      <Icon icon={MessageSquare} size={20} />
    </button>
  </div>
</footer>

<style>
  .bar {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    padding: 0 var(--space-lg);
  }

  /* The logo's box includes the signal arcs, so centring leaves the text above the wordmark. */
  .left {
    display: flex;
    align-items: last baseline;
    gap: var(--space-xl);
  }

  .studio {
    color: var(--color-text-secondary);
  }

  .center {
    display: flex;
    gap: var(--space-sm);
  }

  .mic {
    position: relative;
  }

  .hang-up {
    width: 72px;
  }

  .right {
    display: flex;
    justify-content: flex-end;
  }

  .chat {
    position: relative;
  }

  .chat[aria-pressed='true'] {
    background: var(--color-accent-subtle);
  }

  .unread::after {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 10px;
    height: 10px;
    border-radius: var(--radius-full);
    background: var(--color-accent-default);
    content: '';
  }
</style>
