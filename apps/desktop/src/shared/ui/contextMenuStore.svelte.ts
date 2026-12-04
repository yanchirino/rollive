import type { MenuItem } from './MenuItem';

interface ContextMenuState {
  items: MenuItem[];
  x: number;
  y: number;
}

/** The one context menu on screen, if any; opened by a right click. */
export const contextMenu = $state<{ open: ContextMenuState | null }>({ open: null });

export function openContextMenu(event: MouseEvent, items: MenuItem[]): void {
  event.preventDefault();
  event.stopPropagation();
  contextMenu.open = { items, x: event.clientX, y: event.clientY };
}

export function closeContextMenu(): void {
  contextMenu.open = null;
}
