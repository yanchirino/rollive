<script lang="ts">
  import { Volume2 } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator';
  import LoadingDots from '$src/shared/ui/LoadingDots.svelte';
  import Logo from '$src/shared/ui/Logo.svelte';
  import Icon from '$ui/Icon.svelte';
  import CamToggle from '../devices/CamToggle.svelte';
  import MicToggle from '../devices/MicToggle.svelte';
  import SelfPreview from '../devices/SelfPreview.svelte';
  import { devices } from '../devices/devices.svelte';
  import { prefs } from '../devices/prefs';
  import { playTestTone } from '../devices/playTestTone';
  import { leave, session } from '../session/session.svelte';
</script>

<main class="waiting">
  <div class="thumb"><SelfPreview name={prefs.read().name} /></div>
  <div class="logo"><Logo /></div>
  <section class="message" role="status">
    <h1>{t('waiting.title')}</h1>
    <div class="dots"><LoadingDots /></div>
    {#if session.studio}<p>{session.studio}</p>{/if}
  </section>
  <footer>
    <div class="controls">
      <MicToggle />
      <CamToggle />
      <button class="secondary pill" onclick={() => playTestTone(devices.speakerId)}>
        <Icon icon={Volume2} />
        {t('devices.testAudio')}
      </button>
    </div>
    <button class="secondary pill leave" onclick={leave}>{t('waiting.leave')}</button>
  </footer>
</main>

<style>
  .waiting {
    position: relative;
    display: grid;
    place-items: center;
    min-height: 100vh;
  }

  .thumb {
    position: absolute;
    top: var(--space-2xl);
    left: var(--space-2xl);
    width: 256px;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-lg);
  }

  .logo {
    position: absolute;
    top: var(--space-2xl);
    right: var(--space-2xl);
  }

  .message {
    text-align: center;
  }

  h1 {
    margin: 0;
    font: var(--text-display);
  }

  .dots {
    margin: var(--space-2xl) 0 var(--space-lg);
  }

  p {
    margin: 0;
    color: var(--color-text-secondary);
  }

  footer {
    position: absolute;
    right: var(--space-2xl);
    bottom: var(--space-2xl);
    left: var(--space-2xl);
    display: flex;
    justify-content: center;
  }

  .controls {
    display: flex;
    gap: var(--space-md);
  }

  .pill {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 48px;
    border-radius: var(--radius-full);
  }

  .leave {
    position: absolute;
    right: 0;
    border: 1px solid var(--color-border-default);
  }
</style>
