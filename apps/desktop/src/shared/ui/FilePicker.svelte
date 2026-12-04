<script lang="ts">
  import Button from './Button.svelte';
  import { pickFile } from '../files/pickFile';
  import { t } from '$src/shared/i18n/translator.svelte';

  interface Props {
    path: string;
    extensions: readonly string[];
    onpick: (path: string) => void;
  }

  let { path, extensions, onpick }: Props = $props();

  async function choose() {
    const file = await pickFile(extensions);
    if (file) onpick(file);
  }
</script>

<span class="path" title={path}>{path}</span>
<Button onclick={choose}>{t('add.browse')}</Button>

<style>
  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--color-text-primary);
    font: var(--text-mono);
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
