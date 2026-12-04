const DRAG_TYPE = 'application/x-rollive-index';

/** Native drag-and-drop reordering: `onmove(from, to)` fires when an item is dropped. */
export function reorderable(
  node: HTMLElement,
  params: { index: number; onmove: (from: number, to: number) => void },
) {
  let current = params;
  const dragstart = (event: DragEvent) => {
    event.dataTransfer?.setData(DRAG_TYPE, String(current.index));
  };
  const dragover = (event: DragEvent) => event.preventDefault();
  const drop = (event: DragEvent) => {
    event.preventDefault();
    const from = Number(event.dataTransfer?.getData(DRAG_TYPE));
    if (!Number.isNaN(from) && from !== current.index) current.onmove(from, current.index);
  };
  node.draggable = true;
  node.addEventListener('dragstart', dragstart);
  node.addEventListener('dragover', dragover);
  node.addEventListener('drop', drop);
  return {
    update(next: typeof params) {
      current = next;
    },
    destroy() {
      node.removeEventListener('dragstart', dragstart);
      node.removeEventListener('dragover', dragover);
      node.removeEventListener('drop', drop);
    },
  };
}
