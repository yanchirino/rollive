<script lang="ts">
  import { EllipsisVertical, Fullscreen, PictureInPicture2, Settings } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator';
  import Popover from '$src/shared/ui/Popover.svelte';
  import { clickOutside } from '$ui/clickOutside';
  import Icon from '$ui/Icon.svelte';

  interface Props {
    program: HTMLVideoElement | null;
    canPip: boolean;
    onsettings: () => void;
  }

  let { program, canPip, onsettings }: Props = $props();
  let open = $state(false);

  function run(action: () => unknown) {
    open = false;
    void Promise.resolve(action()).catch(() => undefined);
  }

  function fullscreen() {
    return document.fullscreenElement
      ? document.exitFullscreen()
      : document.documentElement.requestFullscreen();
  }
</script>

<div class="more" use:clickOutside={() => (open = false)}>
  <button
    class="round"
    aria-label={t('controls.more')}
    title={t('controls.more')}
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <Icon icon={EllipsisVertical} size={20} />
  </button>
  {#if open}
    <Popover label={t('controls.more')}>
      <button class="item" role="menuitem" onclick={() => run(fullscreen)}>
        <Icon icon={Fullscreen} />
        {t('more.fullscreen')}
      </button>
      {#if canPip && program}
        <button
          class="item"
          role="menuitem"
          onclick={() => run(() => program?.requestPictureInPicture())}
        >
          <Icon icon={PictureInPicture2} />
          {t('more.pip')}
        </button>
      {/if}
      <button class="item" role="menuitem" onclick={() => run(onsettings)}>
        <Icon icon={Settings} />
        {t('more.settings')}
      </button>
    </Popover>
  {/if}
</div>

<style>
  .more {
    position: relative;
  }

  .item {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    width: 100%;
    height: 40px;
    padding: 0 var(--space-md);
    border: none;
    border-radius: var(--radius-md);
    background: none;
    color: var(--color-text-primary);
    text-align: left;
    white-space: nowrap;
  }

  .item:hover {
    background: var(--color-bg-hover);
  }
</style>
