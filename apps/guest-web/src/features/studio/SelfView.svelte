<script lang="ts">
  import { Maximize2, Mic, MicOff, Minimize2, Minus } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator';
  import Icon from '$ui/Icon.svelte';
  import SelfPreview from '../devices/SelfPreview.svelte';
  import { devices } from '../devices/devices.svelte';
  import { SelfSize } from './SelfSize';

  interface Props {
    name: string;
  }

  let { name }: Props = $props();
  let size = $state<SelfSize>(SelfSize.Normal);
  let offset = $state({ x: 0, y: 0 });
  let drag: {
    x: number;
    y: number;
    left: number;
    right: number;
    top: number;
    bottom: number;
  } | null = null;

  function grab(event: PointerEvent) {
    const tile = event.currentTarget;
    if (!(tile instanceof HTMLElement) || !tile.offsetParent) return;
    if (event.target instanceof Element && event.target.closest('button')) return;
    const box = tile.getBoundingClientRect();
    const area = tile.offsetParent.getBoundingClientRect();
    drag = {
      x: event.clientX - offset.x,
      y: event.clientY - offset.y,
      left: offset.x + area.left - box.left,
      right: offset.x + area.right - box.right,
      top: offset.y + area.top - box.top,
      bottom: offset.y + area.bottom - box.bottom,
    };
    tile.setPointerCapture(event.pointerId);
  }

  function move(event: PointerEvent) {
    if (!drag) return;
    offset = {
      x: Math.min(drag.right, Math.max(drag.left, event.clientX - drag.x)),
      y: Math.min(drag.bottom, Math.max(drag.top, event.clientY - drag.y)),
    };
  }

  function resize(next: SelfSize) {
    // Growing from the corner with a kept offset would push the tile off the stage.
    if (next === SelfSize.Large || size === SelfSize.Large) offset = { x: 0, y: 0 };
    size = next;
  }
</script>

{#if size === SelfSize.Minimized}
  <div
    class="pill"
    role="presentation"
    style:translate="{offset.x}px {offset.y}px"
    onpointerdown={grab}
    onpointermove={move}
    onpointerup={() => (drag = null)}
  >
    <Icon icon={devices.micOn ? Mic : MicOff} />
    <span class="name">{name}</span>
    <button
      class="icon"
      aria-label={t('self.expand')}
      title={t('self.expand')}
      onclick={() => resize(SelfSize.Normal)}
    >
      <Icon icon={Maximize2} />
    </button>
  </div>
{:else}
  <div
    class="card"
    class:large={size === SelfSize.Large}
    role="presentation"
    style:translate="{offset.x}px {offset.y}px"
    onpointerdown={grab}
    onpointermove={move}
    onpointerup={() => (drag = null)}
  >
    <SelfPreview {name} />
    <div class="actions">
      <button
        class="icon"
        aria-label={t('self.minimize')}
        title={t('self.minimize')}
        onclick={() => resize(SelfSize.Minimized)}
      >
        <Icon icon={Minus} />
      </button>
      <button
        class="icon"
        aria-label={t('self.expand')}
        title={t('self.expand')}
        aria-pressed={size === SelfSize.Large}
        onclick={() => resize(size === SelfSize.Large ? SelfSize.Normal : SelfSize.Large)}
      >
        <Icon icon={size === SelfSize.Large ? Minimize2 : Maximize2} />
      </button>
    </div>
  </div>
{/if}

<style>
  .card,
  .pill {
    position: absolute;
    right: var(--space-lg);
    bottom: var(--space-lg);
    border: 1px solid var(--color-border-default);
    cursor: grab;
    touch-action: none;
  }

  .card {
    width: 288px;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-lg);
  }

  .large {
    width: 45%;
  }

  .actions {
    position: absolute;
    top: var(--space-md);
    right: var(--space-sm);
    display: flex;
    gap: var(--space-sm);
  }

  .pill {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    width: 224px;
    height: 40px;
    padding: 0 var(--space-sm) 0 var(--space-lg);
    box-sizing: border-box;
    border-radius: var(--radius-full);
    background: var(--color-bg-raised);
  }

  .card:active,
  .pill:active {
    cursor: grabbing;
  }

  .name {
    flex: 1;
    overflow: hidden;
    font: var(--text-label);
    text-overflow: ellipsis;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: none;
    border-radius: var(--radius-full);
    background: var(--color-bg-canvas);
    color: var(--color-text-primary);
  }
</style>
