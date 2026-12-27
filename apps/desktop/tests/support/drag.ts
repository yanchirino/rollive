import Sortable from 'sortablejs';

/** Moves a row as the drag library does; jsdom has no layout to drag over. */
export function dragRow(rows: HTMLElement[], from: number, to: number) {
  const item = rows[from];
  const list = item?.parentElement;
  const options = list && Sortable.get(list)?.options;
  if (!options) throw new Error('not a sortable row');
  const event = { item, oldIndex: from, newIndex: to } as unknown as Sortable.SortableEvent;
  options.onStart?.(event);
  item.remove();
  list.insertBefore(item, list.children[to] ?? null);
  options.onEnd?.(event);
}
