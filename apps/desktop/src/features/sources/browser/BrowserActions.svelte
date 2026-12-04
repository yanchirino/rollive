<script lang="ts">
  import { MousePointerClick, RefreshCw } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { BrowserSettings } from '$src/shared/bindings/BrowserSettings';
  import type { Source } from '$src/shared/bindings/Source';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import BrowserInteractWindow from './BrowserInteractWindow.svelte';
  import { browserAvailable } from './browserAvailable';

  interface Props {
    source: Source;
    browser: BrowserSettings;
  }

  let { source, browser }: Props = $props();
  let available = $state(false);
  let interacting = $state(false);

  $effect(() => {
    void browserAvailable().then((value) => (available = value));
  });
</script>

<div class="actions">
  <Button
    disabled={!available}
    onclick={() => void call(Command.BrowserRefresh, { source: source.id })}
  >
    <Icon icon={RefreshCw} />{t('browser.refresh')}
  </Button>
  <Button disabled={!available} onclick={() => (interacting = true)}>
    <Icon icon={MousePointerClick} />{t('browser.interact')}
  </Button>
</div>

{#if interacting}
  <BrowserInteractWindow
    source={source.id}
    name={source.name}
    width={browser.width}
    height={browser.height}
    onclose={() => (interacting = false)}
  />
{/if}

<style>
  .actions {
    display: flex;
    gap: var(--space-sm);
  }
</style>
