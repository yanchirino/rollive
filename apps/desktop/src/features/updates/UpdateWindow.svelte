<script lang="ts">
  import {
    ArrowRight,
    CircleCheck,
    PackageOpen,
    RotateCw,
    ScrollText,
    TriangleAlert,
  } from '@lucide/svelte';
  import { formatBytes } from '$src/shared/format/formatBytes';
  import { locale, t } from '$src/shared/i18n/translator.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { recording } from '../recording/recordingStore.svelte';
  import { streaming } from '../streaming/streamingStore.svelte';
  import ReleaseNotes from './ReleaseNotes.svelte';
  import { installUpdate, updates, type ReadyUpdate } from './updateStore.svelte';

  let { update }: { update: ReadyUpdate } = $props();
  const onAir = $derived(streaming.active || recording.active);
  const published = $derived(
    update.publishedAt === null
      ? null
      : new Intl.DateTimeFormat(locale(), { dateStyle: 'long' }).format(update.publishedAt),
  );
  const meta = $derived([published, formatBytes(update.size)].filter(Boolean).join(' · '));

  function close() {
    if (!updates.installing) updates.confirming = false;
  }
</script>

{#snippet footer()}
  <Button disabled={updates.installing} onclick={close}>{t('updates.later')}</Button>
  <Button
    variant="primary"
    disabled={onAir || updates.installing}
    onclick={() => void installUpdate()}
  >
    {updates.installing ? t('updates.installing') : t('updates.install')}
  </Button>
{/snippet}

<Window title={t('updates.confirmTitle')} width={520} compact onclose={close} {footer}>
  <div class="content">
    <div class="versions">
      <span class="current">{update.currentVersion}</span>
      <Icon icon={ArrowRight} />
      <span class="target">{update.version}</span>
      <span class="meta">{meta}</span>
    </div>
    <section>
      <h3><Icon icon={ScrollText} size={14} />{t('updates.notes')}</h3>
      <ReleaseNotes markdown={update.notes} />
    </section>
    <ul>
      <li class="done"><Icon icon={CircleCheck} /><span>{t('updates.downloaded')}</span></li>
      <li class="done"><Icon icon={CircleCheck} /><span>{t('updates.verified')}</span></li>
      <li>
        <Icon icon={PackageOpen} />
        <span>{t('updates.willInstall', { version: update.version })}</span>
      </li>
      <li><Icon icon={RotateCw} /><span>{t('updates.willRestart')}</span></li>
    </ul>
    {#if onAir || updates.failed}
      <p class="warning" class:failed={!onAir} role="alert">
        <Icon icon={TriangleAlert} />{onAir ? t('updates.onAir') : t('updates.installFailed')}
      </p>
    {/if}
  </div>
</Window>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    padding: var(--space-xl);
  }

  .versions {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    color: var(--color-text-secondary);
    font: var(--text-title);
  }

  .target {
    color: var(--color-text-primary);
  }

  .meta {
    margin-left: auto;
    font: var(--text-label);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  h3 {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  ul {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-sm);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-height: 20px;
    color: var(--color-text-secondary);
    font: var(--text-body);
  }

  li > span {
    color: var(--color-text-primary);
  }

  .done {
    color: var(--color-success-default);
  }

  .warning {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-height: 36px;
    margin: 0;
    padding: 0 var(--space-md);
    border-radius: var(--radius-md);
    background: var(--color-warning-subtle);
    color: var(--color-warning-default);
    font: var(--text-body);
  }

  .failed {
    background: var(--color-live-subtle);
    color: var(--color-live-default);
  }
</style>
