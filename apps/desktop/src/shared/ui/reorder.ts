import { dropSlot, slotTarget } from './dropSlot';

const DRAG_THRESHOLD_PX = 4;
const CANCEL_KEY = 'Escape';

interface Reorder {
  index: number;
  onmove: (from: number, to: number) => void;
}

/**
 * Drag reordering of sibling rows with a line where the row will land; `onmove(from, to)` fires
 * on drop. Pointer events, because the native window takes the browser's own drag events.
 */
export function reorderable(node: HTMLElement, params: Reorder) {
  let current = params;
  let startY: number | null = null;
  let slot: number | null = null;

  const rows = () => [...(node.parentElement?.children ?? [])] as HTMLElement[];

  function mark() {
    const all = rows();
    for (const [i, row] of all.entries()) {
      const after = slot === all.length && i === all.length - 1;
      if (i === slot) row.dataset.drop = 'before';
      else if (after) row.dataset.drop = 'after';
      else delete row.dataset.drop;
    }
    all[Math.min(slot ?? 0, all.length - 1)]?.scrollIntoView({ block: 'nearest' });
  }

  function finish() {
    startY = null;
    slot = null;
    delete node.dataset.dragging;
    for (const row of rows()) delete row.dataset.drop;
    window.removeEventListener('pointermove', pointermove);
    window.removeEventListener('pointerup', pointerup);
    window.removeEventListener('pointercancel', finish);
    window.removeEventListener('keydown', keydown, true);
  }

  function pointerdown(event: PointerEvent) {
    const target = event.target as HTMLElement;
    if (event.button !== 0 || target.closest('input, [role="menu"]')) return;
    startY = event.clientY;
    window.addEventListener('pointermove', pointermove);
    window.addEventListener('pointerup', pointerup);
    window.addEventListener('pointercancel', finish);
    window.addEventListener('keydown', keydown, true);
  }

  function pointermove(event: PointerEvent) {
    if (startY === null) return;
    if (slot === null && Math.abs(event.clientY - startY) < DRAG_THRESHOLD_PX) return;
    node.dataset.dragging = '';
    const middles = rows().map((row) => {
      const box = row.getBoundingClientRect();
      return box.top + box.height / 2;
    });
    slot = dropSlot(middles, event.clientY);
    mark();
  }

  function pointerup() {
    const from = rows().indexOf(node);
    const to = slot === null ? from : slotTarget(from, slot);
    if (slot !== null) swallowClick();
    finish();
    if (to !== from) current.onmove(current.index, current.index + to - from);
  }

  function keydown(event: KeyboardEvent) {
    if (event.key !== CANCEL_KEY || slot === null) return;
    event.stopPropagation();
    swallowClickAfterRelease();
    finish();
  }

  node.addEventListener('pointerdown', pointerdown);
  return {
    update(next: Reorder) {
      current = next;
    },
    destroy() {
      finish();
      node.removeEventListener('pointerdown', pointerdown);
    },
  };
}

/** Releasing over the row it started on would also click it. */
function swallowClick() {
  const stop = (event: MouseEvent) => {
    event.stopPropagation();
    event.preventDefault();
  };
  window.addEventListener('click', stop, { capture: true, once: true });
  setTimeout(() => window.removeEventListener('click', stop, true));
}

function swallowClickAfterRelease() {
  window.addEventListener('pointerup', swallowClick, { once: true });
}
