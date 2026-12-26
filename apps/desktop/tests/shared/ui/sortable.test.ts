import Sortable from 'sortablejs';
import { sortable } from '$src/shared/ui/sortable';
import { dragRow } from '$tests/support/drag';

function list(onmove: (from: number, to: number) => Promise<void>) {
  const parent = document.createElement('ul');
  parent.innerHTML = '<li>A</li><li>B</li><li>C</li>';
  document.body.replaceChildren(parent);
  const action = sortable(parent, onmove);
  const rows = () => [...parent.children] as HTMLElement[];
  return { parent, action, rows, order: () => parent.textContent };
}

test('a dropped row reports where it came from and where it landed', () => {
  const onmove = vi.fn(() => Promise.resolve());
  const { rows, order } = list(onmove);
  dragRow(rows(), 0, 2);
  expect(onmove).toHaveBeenLastCalledWith(0, 2);
  expect(order()).toBe('BCA');
  dragRow(rows(), 1, 1);
  expect(onmove).toHaveBeenCalledOnce();
});

test('a row goes back to its place when the new order is not saved', async () => {
  const failure = new Error('not saved');
  const unhandled = vi.fn();
  process.once('unhandledRejection', unhandled);
  const { rows, order } = list(() => Promise.reject(failure));
  dragRow(rows(), 2, 0);
  expect(order()).toBe('CAB');
  await vi.waitFor(() => expect(unhandled.mock.calls[0]?.[0]).toBe(failure));
  expect(order()).toBe('ABC');
});

test('the list stops being sortable with its action', () => {
  const { parent, action } = list(() => Promise.resolve());
  const next = vi.fn(() => Promise.resolve());
  action.update(next);
  dragRow([...parent.children] as HTMLElement[], 0, 1);
  expect(next).toHaveBeenCalledWith(0, 1);
  action.destroy();
  expect(Sortable.get(parent)).toBeFalsy();
});
