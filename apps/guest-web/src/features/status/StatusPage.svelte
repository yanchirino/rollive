<script lang="ts">
  import { t } from '$src/shared/i18n/translator';
  import Logo from '$src/shared/ui/Logo.svelte';
  import Icon from '$ui/Icon.svelte';
  import { acquire } from '../devices/devices.svelte';
  import { restart } from '../session/session.svelte';
  import { StatusKind } from './StatusKind';
  import { statusLook } from './statusLook';

  interface Props {
    kind: StatusKind;
  }

  let { kind }: Props = $props();
  let look = $derived(statusLook[kind]);
</script>

<main class="status">
  <header><Logo /></header>
  <section class="card" role={kind === StatusKind.Reconnecting ? 'status' : 'alert'}>
    <span class="icon {look.tone}" class:busy={kind === StatusKind.Reconnecting}>
      <Icon icon={look.icon} size={22} />
    </span>
    <h1>{t(look.title)}</h1>
    {#if look.detail}<p>{t(look.detail)}</p>{/if}
    {#if kind === StatusKind.Left}
      <button class="primary" onclick={restart}>{t('status.rejoin')}</button>
    {:else if kind === StatusKind.NoMedia}
      <button class="secondary" onclick={() => acquire()}>{t('status.retry')}</button>
    {:else if kind === StatusKind.Full}
      <button class="secondary" onclick={restart}>{t('status.retry')}</button>
    {/if}
  </section>
</main>

<style>
  .status {
    display: grid;
    grid-template-rows: auto 1fr;
    min-height: 100vh;
    padding: var(--space-2xl) var(--space-3xl);
    box-sizing: border-box;
  }

  .card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-lg);
    place-self: center;
    width: min(320px, 100%);
    text-align: center;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
  }

  .warning {
    background: color-mix(in srgb, var(--color-warning-default) 18%, transparent);
  }

  .busy {
    position: relative;
  }

  .busy :global(svg) {
    animation: spin 1.2s cubic-bezier(0.65, 0, 0.35, 1) infinite;
  }

  .busy::before,
  .busy::after {
    position: absolute;
    inset: 0;
    border: 2px solid var(--color-warning-default);
    border-radius: inherit;
    content: '';
    animation: ripple 2.4s ease-out infinite;
  }

  .busy::after {
    animation-delay: 1.2s;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @keyframes ripple {
    from {
      opacity: 0.8;
      transform: scale(1);
    }

    to {
      opacity: 0;
      transform: scale(1.9);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .busy::before,
    .busy::after {
      animation: none;
      opacity: 0;
    }
  }

  .danger {
    background: var(--color-live-subtle);
  }

  h1 {
    margin: 0;
    font: var(--text-heading);
  }

  p {
    margin: 0;
    color: var(--color-text-secondary);
  }

  button {
    margin-top: var(--space-xl);
    min-width: 160px;
  }
</style>
