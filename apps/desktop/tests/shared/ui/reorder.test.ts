import { fireEvent } from '@testing-library/svelte';
import { dropSlot, slotTarget } from '$src/shared/ui/dropSlot';
import { reorderable } from '$src/shared/ui/reorder';
import { dragOver, dragRow } from '$tests/support/drag';

function list(count: number) {
  const onmove = vi.fn();
  const parent = document.createElement('ul');
  const rows = Array.from({ length: count }, (_, index) => {
    const row = document.createElement('li');
    parent.append(row);
    reorderable(row, { index, onmove });
    return row;
  });
  document.body.replaceChildren(parent);
  const marks = () => rows.map((row) => row.dataset.drop);
  return { rows, onmove, marks };
}

test('the pointer picks the nearest gap and a drop below its own row shifts by one', () => {
  expect([0, 25, 65, 200].map((y) => dropSlot([20, 60, 100], y))).toEqual([0, 1, 2, 3]);
  expect(slotTarget(0, 3)).toBe(2);
  expect(slotTarget(2, 0)).toBe(0);
  expect(slotTarget(1, 1)).toBe(1);
  expect(slotTarget(1, 2)).toBe(1);
});

test('dragging marks where the row lands and dropping moves it', async () => {
  const { rows, onmove, marks } = list(3);
  await dragOver(rows, 0, 2);
  expect(rows[0]?.dataset.dragging).toBe('');
  expect(marks()).toEqual([undefined, undefined, 'before']);
  await fireEvent.pointerUp(window);
  expect(onmove).toHaveBeenLastCalledWith(0, 1);
  expect(marks()).toEqual([undefined, undefined, undefined]);
  await dragOver(rows, 0, 3);
  expect(marks()).toEqual([undefined, undefined, 'after']);
  await fireEvent.pointerUp(window);
  expect(onmove).toHaveBeenLastCalledWith(0, 2);
});

test('a drop in place, a plain press and Escape move nothing', async () => {
  const { rows, onmove } = list(3);
  await dragRow(rows, 1, 2);
  await fireEvent.pointerDown(rows[1] as HTMLElement, { button: 0, clientY: 60 });
  await fireEvent.pointerMove(window, { clientY: 61 });
  await fireEvent.pointerUp(window);
  await dragOver(rows, 0, 3);
  await fireEvent.keyDown(window, { key: 'Escape' });
  await fireEvent.pointerUp(window);
  expect(onmove).not.toHaveBeenCalled();
});

test('the click that ends a drag does not reach the row', async () => {
  const { rows } = list(2);
  const onclick = vi.fn();
  rows[0]?.addEventListener('click', onclick);
  await dragOver(rows, 0, 2);
  void fireEvent.pointerUp(window);
  rows[0]?.click();
  expect(onclick).not.toHaveBeenCalled();
  rows[0]?.click();
  expect(onclick).toHaveBeenCalledOnce();
});
