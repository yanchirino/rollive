<script lang="ts">
  import { Mic, Video, type LucideIcon } from '@lucide/svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import { t } from '$src/shared/i18n/translator';
  import Modal from '$src/shared/ui/Modal.svelte';
  import Icon from '$ui/Icon.svelte';
  import { hasCamera } from '../devices/devices.svelte';
  import AudioTab from './AudioTab.svelte';
  import { SettingsTab } from './SettingsTab';
  import VideoTab from './VideoTab.svelte';

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();
  let tab = $state<SettingsTab>(SettingsTab.Audio);

  const tabs: { id: SettingsTab; label: MessageKey; icon: LucideIcon }[] = [
    { id: SettingsTab.Audio, label: 'settings.audio', icon: Mic },
    { id: SettingsTab.Video, label: 'settings.video', icon: Video },
  ];
</script>

<Modal title={t('settings.title')} closeLabel={t('settings.close')} {onclose}>
  <div class="body">
    <div class="tabs" role="tablist">
      {#each tabs as item (item.id)}
        {#if item.id === SettingsTab.Audio || hasCamera()}
          <button
            class="tab"
            role="tab"
            aria-selected={tab === item.id}
            onclick={() => (tab = item.id)}
          >
            <Icon icon={item.icon} />
            {t(item.label)}
          </button>
        {/if}
      {/each}
    </div>
    <div class="content" role="tabpanel">
      {#if tab === SettingsTab.Audio}<AudioTab />{:else}<VideoTab />{/if}
      <button class="primary done" onclick={onclose}>{t('settings.done')}</button>
    </div>
  </div>
</Modal>

<style>
  .body {
    display: grid;
    grid-template-columns: 176px 1fr;
    gap: var(--space-2xl);
  }

  .tabs {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
  }

  .tab {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 36px;
    padding: 0 var(--space-md);
    border: none;
    border-radius: var(--radius-md);
    background: none;
    color: var(--color-text-primary);
  }

  .tab[aria-selected='true'] {
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
  }

  .content {
    display: flex;
    flex-direction: column;
  }

  .done {
    align-self: flex-end;
    width: 100px;
    margin-top: var(--space-2xl);
  }
</style>
