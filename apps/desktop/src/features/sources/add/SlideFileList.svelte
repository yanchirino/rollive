<script lang="ts">
  import { ChevronDown, ChevronUp, Folder, Image, Inbox, Minus, Plus } from '@lucide/svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { FILE_EXTENSIONS } from './FILE_EXTENSIONS';
  import { basename } from '$src/shared/files/basename';

  interface Props {
    files: string[];
  }

  let { files = $bindable() }: Props = $props();
  let selected = $state<number | null>(null);
  const current = $derived(selected !== null && selected < files.length ? selected : null);

  async function addFiles() {
    const picked = await open({
      multiple: true,
      directory: false,
      filters: [{ name: '', extensions: [...FILE_EXTENSIONS.image] }],
    });
    if (picked) files = [...files, ...picked];
  }

  async function addFolder() {
    const folder = await open({ multiple: false, directory: true });
    if (folder) files = [...files, folder];
  }

  function remove() {
    if (current === null) return;
    files = files.filter((_, index) => index !== current);
    selected = files.length === 0 ? null : Math.min(current, files.length - 1);
  }

  function move(offset: number) {
    if (current === null) return;
    const target = current + offset;
    if (target < 0 || target >= files.length) return;
    const next = [...files];
    [next[current], next[target]] = [next[target] ?? '', next[current] ?? ''];
    files = next;
    selected = target;
  }
</script>

<div class="list">
  {#if files.length === 0}
    <p class="empty"><Icon icon={Inbox} size={14} />{t('slideshow.empty')}</p>
  {:else}
    <ul role="listbox" aria-label={t('add.files')}>
      {#each files as file, index (`${index}:${file}`)}
        <li role="option" aria-selected={index === current}>
          <button class:on={index === current} title={file} onclick={() => (selected = index)}>
            <Icon icon={Image} size={14} />{basename(file)}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>
<div class="tools">
  <IconButton icon={Plus} label={t('slideshow.addFiles')} onclick={addFiles} />
  <IconButton icon={Folder} label={t('slideshow.addFolder')} onclick={addFolder} />
  <IconButton
    icon={Minus}
    label={t('slideshow.remove')}
    disabled={current === null}
    onclick={remove}
  />
  <IconButton
    icon={ChevronUp}
    label={t('slideshow.moveUp')}
    disabled={current === null || current === 0}
    onclick={() => move(-1)}
  />
  <IconButton
    icon={ChevronDown}
    label={t('slideshow.moveDown')}
    disabled={current === null || current === files.length - 1}
    onclick={() => move(1)}
  />
</div>

<style>
  .list {
    max-height: 168px;
    overflow: auto;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
  }

  ul {
    margin: 0;
    padding: var(--space-xs);
    list-style: none;
  }

  li button {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    width: 100%;
    height: 32px;
    padding: 0 var(--space-sm);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-primary);
    font: var(--text-body);
    text-align: left;
    cursor: pointer;
  }

  li button.on {
    background: var(--color-accent-subtle);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-xs);
    height: 120px;
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-label);
  }

  .tools {
    display: flex;
    gap: var(--space-sm);
  }
</style>
