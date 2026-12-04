<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from '$src/shared/i18n/translator';
  import Logo from '$src/shared/ui/Logo.svelte';
  import CamToggle from '../devices/CamToggle.svelte';
  import { DeviceKind } from '../devices/DeviceKind';
  import DeviceSelect from '../devices/DeviceSelect.svelte';
  import MicToggle from '../devices/MicToggle.svelte';
  import SelfPreview from '../devices/SelfPreview.svelte';
  import { acquire, devices, hasCamera } from '../devices/devices.svelte';
  import { prefs } from '../devices/prefs';
  import { speakerSelectable } from '../devices/speakerSelectable';
  import { audioContext } from '../devices/audioContext';
  import { lastJoin } from '../session/lastJoin';
  import { join, session } from '../session/session.svelte';

  let name = $state(prefs.read().name);
  let audioOnly = $state(devices.audioOnly);

  function enter(details: { name: string; audioOnly: boolean }) {
    prefs.save({ name: details.name });
    join(details.name, details.audioOnly);
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    // Created inside the click, so the program's sound may autoplay later.
    audioContext();
    enter({ name: name.trim(), audioOnly });
  }

  onMount(() => {
    const kept = lastJoin.read();
    if (kept) ({ name, audioOnly } = kept);
    void acquire(audioOnly).then(() => {
      if (kept && !devices.noMedia) enter(kept);
    });
  });
</script>

<main class="join">
  <header><Logo /></header>
  <section class="media">
    <div class="stage">
      <SelfPreview name={name.trim()} />
      <div class="toggles">
        <MicToggle />
        <CamToggle />
      </div>
    </div>
    <div class="selects">
      <DeviceSelect kind={DeviceKind.Mic} pill />
      {#if speakerSelectable()}<DeviceSelect kind={DeviceKind.Speaker} pill />{/if}
      {#if hasCamera()}<DeviceSelect kind={DeviceKind.Camera} pill />{/if}
    </div>
  </section>
  <form class="form" onsubmit={submit}>
    <h1>{t('join.title')}</h1>
    {#if session.studio}<p class="studio">{session.studio}</p>{/if}
    <input
      class="field"
      aria-label={t('join.name')}
      placeholder={t('join.name')}
      bind:value={name}
      autocomplete="name"
      required
    />
    <label class="check">
      <input type="checkbox" bind:checked={audioOnly} onchange={() => acquire(audioOnly)} />
      {t('join.audioOnly')}
    </label>
    {#if session.refused}
      <p class="error" role="alert">{t(`refused.${session.refused}`)}</p>
    {/if}
    <button class="primary" type="submit">{t('join.enter')}</button>
  </form>
</main>

<style>
  .join {
    display: grid;
    grid-template-columns: minmax(0, 760px) minmax(280px, 360px);
    grid-template-rows: auto 1fr;
    gap: var(--space-3xl) 80px;
    justify-content: center;
    align-items: center;
    min-height: 100vh;
    padding: var(--space-2xl) var(--space-3xl);
    box-sizing: border-box;
  }

  header {
    grid-column: 1 / -1;
    align-self: start;
  }

  .media {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
  }

  .stage {
    position: relative;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-xl);
  }

  .toggles {
    position: absolute;
    bottom: var(--space-xl);
    left: 50%;
    display: flex;
    gap: var(--space-lg);
    transform: translateX(-50%);
  }

  .selects {
    display: grid;
    grid-auto-columns: 1fr;
    grid-auto-flow: column;
    gap: var(--space-sm);
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
  }

  h1 {
    margin: 0;
    font: var(--text-display);
  }

  .studio {
    margin: calc(var(--space-sm) * -1) 0 var(--space-lg);
    color: var(--color-text-secondary);
  }

  .check {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .error {
    margin: 0;
    color: var(--color-live-default);
  }

  @media (width < 900px) {
    .join {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
