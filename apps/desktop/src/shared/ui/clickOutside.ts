import type { Action } from 'svelte/action';

/** Calls the handler whenever a pointer goes down outside the node. */
export const clickOutside: Action<HTMLElement, () => void> = (node, onoutside) => {
  let handler = onoutside;
  const listener = (event: PointerEvent) => {
    if (event.target instanceof Node && !node.contains(event.target)) handler();
  };
  window.addEventListener('pointerdown', listener);
  return {
    update(next: () => void) {
      handler = next;
    },
    destroy() {
      window.removeEventListener('pointerdown', listener);
    },
  };
};
