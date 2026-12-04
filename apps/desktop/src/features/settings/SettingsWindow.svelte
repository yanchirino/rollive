<script lang="ts">
  import { matchesQuery } from '$src/shared/text/matchesQuery';
  import { onMount } from 'svelte';
  import { WandSparkles } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import AccountsSection from './accounts/AccountsSection.svelte';
  import type { AccountsDraft } from './accounts/AccountsDraft';
  import { applyAccounts } from './accounts/applyAccounts';
  import HotkeysSection from './hotkeys/HotkeysSection.svelte';
  import type { Hotkey } from '$src/shared/bindings/Hotkey';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import { setHotkeys, setOutput } from '../setups/setupStore.svelte';
  import type { SettingsDraft } from './SettingsDraft';
  import GeneralSection from './general/GeneralSection.svelte';
  import OutputSection from './output/OutputSection.svelte';
  import VideoSection from './video/VideoSection.svelte';
  import AudioSection from './audio/AudioSection.svelte';
  import AccessibilitySection from './accessibility/AccessibilitySection.svelte';
  import AdvancedSection from './advanced/AdvancedSection.svelte';
  import { prefs, savePrefs } from './prefs/prefsStore.svelte';
  import { SettingsSection } from './SettingsSection';
  import { settingsSections } from './settingsSections';
  import { View } from '../studio/View';
  import { openView, studio } from '../studio/studioStore.svelte';
  import { setCameraOutput } from '../virtualCamera/virtualCameraStore.svelte';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  let section = $state<SettingsSection>(studio.settingsSection);
  let draft = $state<SettingsDraft | null>(null);
  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
  let query = $state('');
  const shown = $derived(settingsSections.filter((item) => matchesQuery(t(item.label), query)));
  let accounts = $state<AccountsDraft>({ destinations: prefs.value?.destinations ?? [], keys: {} });
  // svelte-ignore state_referenced_locally
  let hotkeys = $state<Hotkey[]>(setup.hotkeys);
  let defaults = $state<Hotkey[]>([]);

  onMount(() => {
    void call(Command.DefaultHotkeys, {}).then((list) => (defaults = list));
    void call(Command.AppPrefs, {}).then((loaded) => {
      draft = {
        prefs: loaded,
        video: { ...setup.video },
        recording: { ...setup.recording },
        stream: { ...setup.stream },
        audio: { ...setup.audio.options },
        virtualCamera: setup.virtualCamera,
        tunnelToken: '',
        remotePassword: '',
      };
    });
  });

  async function apply() {
    if (!same(hotkeys, setup.hotkeys)) await setHotkeys(hotkeys);
    if (!draft) return;
    await applyAccounts(draft.prefs.destinations, accounts);
    accounts.keys = {};
    draft.prefs = { ...draft.prefs, destinations: accounts.destinations };
    await savePrefs(draft.prefs);
    const output = {
      video: draft.video,
      recording: draft.recording,
      stream: draft.stream,
      audio: draft.audio,
    };
    const saved = {
      video: setup.video,
      recording: setup.recording,
      stream: setup.stream,
      audio: setup.audio.options,
    };
    if (!same(output, saved)) await setOutput(output);
    if (!same(draft.virtualCamera, setup.virtualCamera)) {
      await setCameraOutput(draft.virtualCamera);
    }
    if (draft.remotePassword) {
      await call(Command.SetRemotePassword, { password: draft.remotePassword });
      draft.remotePassword = '';
    }
    if (draft.tunnelToken) {
      await call(Command.SetTunnelToken, { token: draft.tunnelToken });
      draft.tunnelToken = '';
    }
  }

  async function accept() {
    await apply();
    onclose();
  }
</script>

{#snippet footer()}
  <Button onclick={onclose}>{t('common.cancel')}</Button>
  <Button onclick={apply}>{t('settings.apply')}</Button>
  <Button variant="primary" onclick={accept}>{t('settings.accept')}</Button>
{/snippet}

<Window title={t('rail.settings')} {onclose} {footer}>
  <div class="layout">
    <nav class="nav" aria-label={t('rail.settings')}>
      <Field
        bind:value={query}
        label={t('settings.search')}
        placeholder={t('settings.search')}
        type="search"
      />
      {#each shown as item (item.section)}
        <button
          class="item"
          class:active={section === item.section}
          aria-current={section === item.section}
          onclick={() => (section = item.section)}
        >
          <Icon icon={item.icon} size={14} />{t(item.label)}
        </button>
      {/each}
      <span class="spacer"></span>
      <button class="item" onclick={() => openView(View.Wizard)}>
        <Icon icon={WandSparkles} size={14} />{t('wizard.title')}
      </button>
    </nav>
    <div class="page">
      {#if section === SettingsSection.Accounts}
        <AccountsSection bind:draft={accounts} />
      {:else if section === SettingsSection.Hotkeys}
        <HotkeysSection
          bind:hotkeys
          {defaults}
          sources={setup.scenes.sources}
          scenes={setup.scenes.scenes}
          transitions={setup.transitions}
        />
      {:else if draft}
        {#if section === SettingsSection.General}
          <GeneralSection bind:draft />
        {:else if section === SettingsSection.Output}
          <OutputSection bind:draft kind={setup.kind} />
        {:else if section === SettingsSection.Audio}
          <AudioSection bind:draft />
        {:else if section === SettingsSection.Video}
          <VideoSection bind:draft />
        {:else if section === SettingsSection.Accessibility}
          <AccessibilitySection bind:draft />
        {:else}
          <AdvancedSection bind:draft collection={setup.scenes} />
        {/if}
      {/if}
    </div>
  </div>
</Window>

<style>
  .layout {
    display: grid;
    grid-template-columns: 220px 1fr;
    height: 100%;
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--space-md) var(--space-sm);
    border-right: 1px solid var(--color-border-subtle);
    background: var(--color-bg-surface);
  }

  .item {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 32px;
    padding: 0 var(--space-md);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-secondary);
    font: var(--text-body);
    cursor: pointer;
  }

  .item.active {
    background: var(--color-accent-subtle);
    color: var(--color-text-primary);
  }

  .spacer {
    flex: 1;
  }

  .page {
    overflow: auto;
    padding: var(--space-xl);
  }
</style>
