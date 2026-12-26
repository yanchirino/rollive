import Sortable from 'sortablejs';

const SHIFT_MS = 150;
const CLICK_TOLERANCE_PX = 4;
/** Typing in a row or choosing from its menu must not drag it. */
const NOT_DRAGGABLE = 'input, [role="menu"]';

type Move = (from: number, to: number) => Promise<void>;

/** Lets the user drag the children of `list`; `onmove(from, to)` saves the new order. */
export function sortable(list: HTMLElement, onmove: Move) {
  let move = onmove;
  let before: Element | null = null;

  const instance = Sortable.create(list, {
    // The native window takes the browser's own drag events, so the library follows the pointer.
    forceFallback: true,
    fallbackOnBody: true,
    fallbackTolerance: CLICK_TOLERANCE_PX,
    fallbackClass: 'drag-card',
    ghostClass: 'drop-slot',
    animation: SHIFT_MS,
    direction: 'vertical',
    filter: NOT_DRAGGABLE,
    preventOnFilter: false,
    onStart({ item }) {
      before = item.nextElementSibling;
    },
    onEnd({ item, oldIndex, newIndex }) {
      if (oldIndex === undefined || newIndex === undefined || oldIndex === newIndex) return;
      const home = before;
      move(oldIndex, newIndex).catch((error: unknown) => {
        list.insertBefore(item, home);
        throw error;
      });
    },
  });

  return {
    update(next: Move) {
      move = next;
    },
    destroy() {
      instance.destroy();
    },
  };
}
