<script lang="ts">
  import { Folder } from '@lucide/svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { basename } from '$src/shared/files/basename';
  import { pickFile } from '$src/shared/files/pickFile';

  interface Props {
    path: string;
    label: string;
    extensions: readonly string[];
    missing?: boolean;
    onchange: (path: string) => void;
  }

  let { path, label, extensions, missing = false, onchange }: Props = $props();

  async function browse() {
    const picked = await pickFile(extensions, label);
    if (picked) onchange(picked);
  }
</script>

<div class="file">
  <div class="line">
    <span
      class="path"
      class:missing
      role="textbox"
      aria-readonly="true"
      aria-label={label}
      title={path}
    >
      {basename(path)}
    </span>
    <IconButton icon={Folder} label={t('transition.browse')} onclick={browse} />
  </div>
  {#if missing}<span class="error">{t('transition.missingFile')}</span>{/if}
</div>

<style>
  .file {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-xs);
    min-width: 0;
  }

  .line {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .path {
    flex: 1;
    min-width: 0;
    height: 32px;
    padding: 0 var(--space-md);
    overflow: hidden;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    color: var(--color-text-primary);
    font: var(--text-mono);
    line-height: 30px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .path.missing {
    border-color: var(--color-live-default);
  }

  .error {
    color: var(--color-live-default);
    font: var(--text-label);
  }
</style>
