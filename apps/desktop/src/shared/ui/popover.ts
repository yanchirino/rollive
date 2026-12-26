import type { Action } from 'svelte/action';
import { popoverPosition, type PopoverAlign } from './popoverPosition';

/**
 * Shows the node in the browser's top layer, next to its parent, so no card or scrolling list
 * can clip it. It stays where it is in the document: outside clicks and focus keep working.
 */
export const popover: Action<HTMLElement, PopoverAlign | undefined> = (node, align) => {
  const anchor = node.parentElement;
  if (!anchor) return;

  function place() {
    if (!anchor) return;
    const { left, top } = popoverPosition(
      anchor.getBoundingClientRect(),
      { width: node.offsetWidth, height: node.offsetHeight },
      align,
      { width: window.innerWidth, height: window.innerHeight },
    );
    node.style.left = `${left}px`;
    node.style.top = `${top}px`;
  }

  // The rows under a menu can be dragged; a press inside it must not reach them.
  const keep = (event: Event) => event.stopPropagation();

  node.classList.add('floating');
  node.popover = 'manual';
  node.showPopover?.();
  place();
  const resized = new ResizeObserver(place);
  resized.observe(node);
  node.addEventListener('pointerdown', keep);
  window.addEventListener('scroll', place, true);
  window.addEventListener('resize', place);
  return {
    destroy() {
      resized.disconnect();
      window.removeEventListener('scroll', place, true);
      window.removeEventListener('resize', place);
    },
  };
};
