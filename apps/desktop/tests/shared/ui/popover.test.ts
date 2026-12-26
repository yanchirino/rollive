import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import Menu from '$src/shared/ui/Menu.svelte';
import { popoverPosition } from '$src/shared/ui/popoverPosition';

const viewport = { width: 800, height: 600 };
const size = { width: 220, height: 100 };
const box = (left: number, top: number) => new DOMRect(left, top, 24, 24);

test('a popover hangs from its anchor by either edge', () => {
  expect(popoverPosition(box(400, 100), size, 'end', viewport)).toEqual({ left: 204, top: 128 });
  expect(popoverPosition(box(400, 100), size, 'start', viewport)).toEqual({ left: 400, top: 128 });
});

test('a popover stays inside the window', () => {
  expect(popoverPosition(box(20, 100), size, 'end', viewport).left).toBe(8);
  expect(popoverPosition(box(790, 100), size, 'start', viewport).left).toBe(572);
  expect(popoverPosition(box(400, 560), size, 'end', viewport).top).toBe(456);
  const tall = { width: 220, height: 590 };
  expect(popoverPosition(box(400, 300), tall, 'end', viewport).top).toBe(8);
});

test('a menu opens in the top layer and keeps its presses from the row under it', async () => {
  const showPopover = vi.fn();
  HTMLElement.prototype.showPopover = showPopover;
  const onselect = vi.fn();
  render(Menu, { label: 'Opciones', items: [{ label: 'Borrar', danger: true, onselect }] });
  const pressed = vi.fn();
  document.body.addEventListener('pointerdown', pressed);
  const trigger = screen.getByRole('button', { name: 'Opciones' });
  await userEvent.click(trigger);
  expect(showPopover).toHaveBeenCalledOnce();
  pressed.mockClear();
  const item = screen.getByRole('menuitem', { name: 'Borrar' });
  await fireEvent.pointerDown(item);
  expect(pressed).not.toHaveBeenCalled();
  await fireEvent.scroll(window);
  await userEvent.click(item);
  expect(onselect).toHaveBeenCalledOnce();
  expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  await userEvent.click(trigger);
  await fireEvent.keyDown(window, { key: 'Escape' });
  expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  await userEvent.click(trigger);
  await fireEvent.pointerDown(document.body);
  expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  document.body.removeEventListener('pointerdown', pressed);
  Reflect.deleteProperty(HTMLElement.prototype, 'showPopover');
});
