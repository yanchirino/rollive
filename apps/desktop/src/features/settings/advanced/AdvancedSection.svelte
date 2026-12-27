<script lang="ts">
  import { operate } from '$src/shared/ipc/operate';
  import { call } from '$src/shared/ipc/call';
  import { Command } from '$src/shared/ipc/Command';
  import SectionTitle from '$src/shared/ui/SectionTitle.svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import SettingGroups from '../SettingGroups.svelte';
  import { onMount } from 'svelte';
  import {
    EthernetPort,
    Folder,
    FolderOpen,
    Globe,
    KeyRound,
    ListFilter,
    Plug,
    Power,
    QrCode,
    RadioTower,
    RotateCw,
    ScrollText,
  } from '@lucide/svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import type { LogLevel } from '$src/shared/bindings/LogLevel';
  import type { MessageKey } from '$src/shared/i18n/types';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SettingsDraft } from '../SettingsDraft';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import VirtualCameraSettings from '../../virtualCamera/VirtualCameraSettings.svelte';
  import ColorGroup from './ColorGroup.svelte';
  import ExtensionsGroup from './ExtensionsGroup.svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import HelpLink from '$src/shared/ui/HelpLink.svelte';
  import HelpPopover from '$src/shared/ui/HelpPopover.svelte';
  import { CloudflareLink } from './CloudflareLink';
  import CloudflareLogo from './CloudflareLogo.svelte';

  interface Props {
    draft: SettingsDraft;
    collection: SceneCollection;
  }

  let { draft = $bindable(), collection }: Props = $props();
  let connection = $state<{ url: string; qr: string } | null>(null);
  let port = $derived(String(draft.prefs.remote.port));

  let plugins = $state<string[]>([]);
  const cloudflareSteps: readonly MessageKey[] = [
    'cloudflare.step.create',
    'cloudflare.step.token',
    'cloudflare.step.domain',
  ];
  const cloudflareLinks: readonly { url: CloudflareLink; label: MessageKey }[] = [
    { url: CloudflareLink.Dashboard, label: 'cloudflare.dashboard' },
    { url: CloudflareLink.Guide, label: 'cloudflare.guide' },
  ];

  onMount(() => {
    void operate('plugins', {}).then((names) => (plugins = names));
  });

  async function reloadPlugins() {
    plugins = await operate('reload_plugins', {});
  }

  async function showConnection() {
    connection = await call(Command.RemoteConnection, {});
  }

  const levels: readonly { value: LogLevel; label: MessageKey }[] = [
    { value: 'error', label: 'advanced.level.error' },
    { value: 'warn', label: 'advanced.level.warn' },
    { value: 'info', label: 'advanced.level.info' },
    { value: 'debug', label: 'advanced.level.debug' },
  ];
</script>

<SectionTitle text={t('settings.advanced')} />
<SettingGroups>
  <ColorGroup bind:color={draft.video.color} />
  <VirtualCameraSettings bind:output={draft.virtualCamera} {collection} />
  <SettingGroup icon={RadioTower} title={t('advanced.remote')}>
    <FormRow layout={FormRowLayout.Setting} icon={Power} label={t('advanced.remoteEnabled')}>
      <Toggle bind:checked={draft.prefs.remote.enabled} label={t('advanced.remoteEnabled')} />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={EthernetPort} label={t('advanced.port')}>
      <Field
        bind:value={port}
        label={t('advanced.port')}
        type="number"
        mono
        onchange={() => (draft.prefs.remote.port = Number(port) || 0)}
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={KeyRound} label={t('advanced.password')}>
      <Field
        bind:value={draft.remotePassword}
        label={t('advanced.password')}
        type="password"
        mono
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={QrCode} label={t('advanced.connection')}>
      <Button onclick={showConnection}><Icon icon={QrCode} />{t('advanced.showQr')}</Button>
    </FormRow>
    {#if connection}
      <div class="qr">
        <img src={connection.qr} alt={t('advanced.qr')} width="160" height="160" />
        <code>{connection.url}</code>
      </div>
    {/if}
  </SettingGroup>
  <SettingGroup title={t('advanced.tunnel')}>
    {#snippet lead()}<CloudflareLogo />{/snippet}
    {#snippet aside()}
      <HelpPopover label={t('cloudflare.help')}>
        <ol class="steps">
          {#each cloudflareSteps as step (step)}<li>{t(step)}</li>{/each}
        </ol>
        <span class="links">
          {#each cloudflareLinks as link (link.url)}
            <HelpLink label={t(link.label)} onclick={() => openUrl(link.url)} />
          {/each}
        </span>
      </HelpPopover>
    {/snippet}
    <FormRow layout={FormRowLayout.Setting} icon={Globe} label={t('advanced.domain')}>
      <Field
        bind:value={draft.prefs.guestDomain}
        label={t('advanced.domain')}
        placeholder={t('advanced.domainPlaceholder')}
        mono
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={KeyRound} label={t('advanced.token')}>
      <Field bind:value={draft.tunnelToken} label={t('advanced.token')} type="password" mono />
    </FormRow>
  </SettingGroup>
  <ExtensionsGroup bind:disabled={draft.prefs.disabledExtensions} />
  <SettingGroup icon={Plug} title={t('advanced.plugins')}>
    <FormRow layout={FormRowLayout.Setting} icon={Folder} label={t('advanced.pluginFolder')}>
      <Button onclick={() => operate('open_plugins', {})}>
        <Icon icon={FolderOpen} />{t('advanced.open')}
      </Button>
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={Plug} label={t('advanced.activePlugins')}>
      <span class="count" title={plugins.join(', ')}>{plugins.length}</span>
      <Button onclick={reloadPlugins}><Icon icon={RotateCw} />{t('advanced.reload')}</Button>
    </FormRow>
  </SettingGroup>
  <SettingGroup icon={ScrollText} title={t('advanced.logs')}>
    <FormRow layout={FormRowLayout.Setting} icon={ListFilter} label={t('advanced.logLevel')}>
      <Select
        bind:value={draft.prefs.logLevel}
        label={t('advanced.logLevel')}
        options={labelledOptions(levels)}
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={Folder} label={t('advanced.logFolder')}>
      <Button onclick={() => operate('open_logs', {})}>
        <Icon icon={FolderOpen} />{t('advanced.open')}
      </Button>
    </FormRow>
  </SettingGroup>
</SettingGroups>

<style>
  .steps {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    margin: 0;
    padding-left: var(--space-lg);
    color: var(--color-text-secondary);
    font: var(--text-body);
  }

  .links {
    display: flex;
    gap: var(--space-md);
  }

  .qr {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-sm);
    padding: var(--space-md);
    border-top: 1px solid var(--color-border-subtle);
  }

  .qr img {
    border-radius: var(--radius-sm);
    background: var(--color-text-primary);
  }

  .qr code {
    color: var(--color-text-secondary);
    font: var(--text-mono-small);
  }

  .count {
    color: var(--color-text-primary);
    font: var(--text-mono);
  }
</style>
