<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import { TooltipPlacement } from './TooltipPlacement';
  import { tooltipPosition, type TooltipPosition } from './tooltipPosition';

  interface Props {
    text?: string;
    hint?: string;
    content?: Snippet;
    placement?: TooltipPlacement;
    children: Snippet;
  }

  let { text, hint, content, placement = TooltipPlacement.Right, children }: Props = $props();
  let anchor = $state<HTMLElement>();
  let tip = $state<HTMLElement>();
  let position = $state<TooltipPosition | null>(null);

  async function show() {
    position = { left: 0, top: 0, arrow: 0, placement };
    await tick();
    if (!anchor || !tip) return;
    position = tooltipPosition(
      anchor.getBoundingClientRect(),
      tip.getBoundingClientRect(),
      placement,
      {
        width: window.innerWidth,
        height: window.innerHeight,
      },
    );
  }

  function hide() {
    position = null;
  }
</script>

<span
  class="anchor"
  bind:this={anchor}
  role="presentation"
  onpointerenter={show}
  onpointerleave={hide}
  onfocusin={show}
  onfocusout={hide}
>
  {@render children()}
  <span
    class="tip {position?.placement ?? placement}"
    class:shown={position}
    role="tooltip"
    bind:this={tip}
    style:left="{position?.left ?? 0}px"
    style:top="{position?.top ?? 0}px"
    style:--arrow="{position?.arrow ?? 0}px"
  >
    {#if content}{@render content()}{:else}{text}{#if hint}<span class="hint">
          {hint}
        </span>{/if}{/if}
  </span>
</span>

<style>
  .anchor {
    display: inline-flex;
  }

  .tip {
    position: fixed;
    z-index: 300;
    padding: 6px 10px;
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-sm);
    background: var(--color-bg-overlay);
    box-shadow: var(--shadow-popover);
    font: var(--text-label);
    font-weight: 600;
    white-space: nowrap;
    visibility: hidden;
    pointer-events: none;
  }

  .tip.shown {
    visibility: visible;
  }

  .tip::before {
    position: absolute;
    top: var(--arrow);
    left: -5px;
    width: 8px;
    height: 8px;
    border: inherit;
    border-width: 0 0 1px 1px;
    background: inherit;
    content: '';
    transform: translateY(-50%) rotate(45deg);
  }

  .tip.below::before {
    top: -5px;
    left: var(--arrow);
    border-width: 1px 0 0 1px;
    transform: translateX(-50%) rotate(45deg);
  }

  .tip.left::before {
    right: -5px;
    left: auto;
    border-width: 1px 1px 0 0;
  }

  .hint {
    display: block;
    width: max-content;
    max-width: 240px;
    margin-top: 2px;
    color: var(--color-text-secondary);
    font-weight: 400;
    white-space: normal;
  }
</style>
