<script lang="ts">
  import { clickOutside } from '$src/shared/ui/clickOutside';
  import { onMount } from 'svelte';
  import { ChevronDown, LoaderCircle, Lock, Video } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import MenuList from '$src/shared/ui/MenuList.svelte';
  import type { MenuItem } from '$src/shared/ui/MenuItem';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
  import { CAMERA_STATE_LABELS } from './cameraStateLabels';
  import { outputMenu } from './outputMenu';
  import {
    camera,
    refreshCamera,
    setCameraOutput,
    toggleCamera,
  } from './virtualCameraStore.svelte';

  interface Props {
    collection: SceneCollection;
  }

  let { collection }: Props = $props();
  let open = $state(false);
  const status = $derived(camera.status);
  const items = $derived(open ? outputMenu(status.output, collection, setCameraOutput) : []);

  onMount(() => {
    void refreshCamera();
  });

  function choose(item: MenuItem) {
    open = false;
    item.onselect?.();
  }
</script>

{#if status.available}
  <div class="split" class:active={status.active} use:clickOutside={() => (open = false)}>
    <button
      class="main"
      aria-pressed={status.active}
      disabled={camera.starting}
      onclick={toggleCamera}
    >
      {#if camera.starting}
        <span class="spin"><Icon icon={LoaderCircle} size={14} /></span>{t(
          'virtualCamera.starting',
        )}
      {:else}
        <Icon icon={Video} size={14} />{t('virtualCamera.title')}
      {/if}
    </button>
    <Tooltip text={t('virtualCamera.output')} placement={TooltipPlacement.Below}>
      <button
        class="more"
        aria-label={t('virtualCamera.output')}
        aria-haspopup="menu"
        aria-expanded={open}
        onclick={() => (open = !open)}
      >
        <Icon icon={ChevronDown} size={14} />
      </button>
    </Tooltip>
    {#if open}
      <div class="popover">
        <MenuList {items} label={t('virtualCamera.output')} onchoose={choose} />
      </div>
    {/if}
  </div>
{:else}
  <Tooltip text={t(CAMERA_STATE_LABELS[status.state])} placement={TooltipPlacement.Below}>
    <div class="split">
      <button class="main" disabled>
        <Icon icon={Lock} size={14} />{t('virtualCamera.title')}
      </button>
      <button class="more" aria-label={t('virtualCamera.output')} disabled>
        <Icon icon={ChevronDown} size={14} />
      </button>
    </div>
  </Tooltip>
{/if}

<style>
  .split {
    position: relative;
    display: inline-flex;
    height: 32px;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .split.active {
    border-color: var(--color-accent-default);
    background: var(--color-accent-subtle);
  }

  button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-sm);
    border: none;
    background: none;
    color: var(--color-text-primary);
    font: var(--text-label);
    font-weight: 600;
    cursor: pointer;
  }

  button:disabled {
    color: var(--color-text-tertiary);
    cursor: default;
  }

  .active button {
    color: var(--color-accent-default);
  }

  .main {
    padding: 0 var(--space-md);
  }

  .more {
    padding: 0 var(--space-sm);
    border-left: 1px solid var(--color-border-default);
  }

  .spin {
    display: inline-flex;
    color: var(--color-accent-default);
    animation: spin 1s linear infinite;
  }

  .popover {
    position: absolute;
    top: calc(100% + var(--space-xs));
    right: 0;
    z-index: 20;
  }

  .popover :global(.nested) {
    right: 100%;
    left: auto;
  }
</style>
