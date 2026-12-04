<script lang="ts">
  import { pickFile } from '$src/shared/files/pickFile';
  import { Plus, Puzzle, Trash2 } from '@lucide/svelte';
  import Badge from '$src/shared/ui/Badge.svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import SettingGroup from '../SettingGroup.svelte';
  import { EXTENSION_FILE_TYPES } from '../../extensions/EXTENSION_FILE_TYPES';
  import { extensionKindLabels } from '../../extensions/extensionKindLabels';
  import { installed, loadExtensions } from '../../extensions/extensionsStore.svelte';

  interface Props {
    disabled: string[];
  }

  let { disabled = $bindable() }: Props = $props();
  let failure = $state<string | null>(null);

  function setEnabled(id: string, enabled: boolean) {
    disabled = enabled ? disabled.filter((d) => d !== id) : [...disabled, id];
  }

  async function add() {
    const path = await pickFile(EXTENSION_FILE_TYPES);
    if (!path) return;
    try {
      await call(Command.InstallExtension, { path });
      failure = null;
    } catch (error) {
      failure = String(error);
    }
    await loadExtensions();
  }

  async function remove(id: string) {
    await call(Command.RemoveExtension, { id });
    disabled = disabled.filter((d) => d !== id);
    await loadExtensions();
  }
</script>

<SettingGroup title={t('extensions.title')}>
  {#if installed.list.length === 0}
    <div class="empty"><Icon icon={Puzzle} size={20} />{t('extensions.empty')}</div>
  {:else}
    <ul>
      {#each installed.list as m (m.id)}
        <li>
          <span class="tile"><Icon icon={Puzzle} size={14} /></span>
          <span class="name"><strong>{m.name}</strong><code>{m.version}</code></span>
          <Badge>{t(extensionKindLabels[m.kind.type])}</Badge>
          <Toggle
            checked={!disabled.includes(m.id)}
            label={t('extensions.enabled')}
            onchange={(on) => setEnabled(m.id, on)}
          />
          <IconButton icon={Trash2} label={t('extensions.remove')} onclick={() => remove(m.id)} />
        </li>
      {/each}
    </ul>
  {/if}
  <div class="actions" class:centered={installed.list.length === 0}>
    <Button onclick={add}><Icon icon={Plus} />{t('extensions.add')}</Button>
    {#if failure}<span class="failure" title={failure}>{t('extensions.invalid')}</span>{/if}
  </div>
</SettingGroup>

<style>
  ul {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0 var(--space-md);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    height: 56px;
    border-bottom: 1px solid var(--color-border-subtle);
  }

  .tile {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
  }

  .name {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  strong {
    overflow: hidden;
    font: var(--text-body);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  code {
    color: var(--color-text-tertiary);
    font: var(--text-mono-small);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-sm);
    padding: var(--space-xl) 0 var(--space-md);
    color: var(--color-text-tertiary);
    font: var(--text-label);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-md);
  }

  .actions.centered {
    justify-content: center;
  }

  .failure {
    color: var(--color-live-default);
    font: var(--text-label);
  }
</style>
