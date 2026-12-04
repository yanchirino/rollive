import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ContextMenu from '$src/shared/ui/ContextMenu.svelte';
import { contextMenu, openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
import SourcesPanel from '$src/features/sources/SourcesPanel.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

test('right click on a source opens its menu where the pointer is', async () => {
  const current = richSetup();
  const { calls } = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  render(ContextMenu);
  render(SourcesPanel, {
    scene: current.scenes.scenes[0] as never,
    collection: current.scenes,
    canvas: { width: 1920, height: 1080 },
    onadd: vi.fn(),
  });
  await fireEvent.contextMenu(screen.getByText('Cámara'), { clientX: 40, clientY: 60 });
  const menu = await screen.findByRole('menu');
  expect(menu.parentElement).toHaveStyle({ left: '40px', top: '60px' });
  await userEvent.click(screen.getByRole('menuitem', { name: 'Traer adelante' }));
  await fireEvent.contextMenu(screen.getByText('Micrófono'));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Enviar atrás' }));
  const sent = sceneCommands(calls);
  expect(sent).toEqual([
    { op: 'moveItem', scene: 's1', item: 'cam-item', to: 1 },
    { op: 'moveItem', scene: 's1', item: 'mic-item', to: 0 },
  ]);
  await fireEvent.contextMenu(screen.getByText('Cámara'));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Propiedades y filtros' }));
  expect(studio.view).toBe('sourceProperties');
  expect(screen.queryByRole('menu')).not.toBeInTheDocument();
});

test('escape, outside clicks and disabled items', async () => {
  render(ContextMenu);
  const onselect = vi.fn();
  openContextMenu(new MouseEvent('contextmenu'), [
    { label: 'Uno', onselect },
    { label: 'Dos', onselect, disabled: true },
  ]);
  expect(await screen.findByRole('menuitem', { name: 'Dos' })).toBeDisabled();
  await fireEvent.keyDown(window, { key: 'Escape' });
  expect(contextMenu.open).toBeNull();
  openContextMenu(new MouseEvent('contextmenu'), [{ label: 'Uno', onselect }]);
  await screen.findByRole('menu');
  await fireEvent.pointerDown(screen.getByRole('menu'));
  expect(contextMenu.open).not.toBeNull();
  await fireEvent.pointerDown(document.body);
  expect(contextMenu.open).toBeNull();
  expect(onselect).not.toHaveBeenCalled();
});

test('submenus open on hover or click, with blocks and headings', async () => {
  render(ContextMenu);
  const onselect = vi.fn();
  openContextMenu(new MouseEvent('contextmenu'), [
    {
      label: 'Más',
      children: [
        { label: 'Hijo', onselect },
        { label: 'Otro', separated: true, heading: 'Sección', checked: false, onselect },
      ],
    },
    { label: 'Cerrado', disabled: true, children: [{ label: 'Nunca', onselect }] },
    { label: 'Suelto', separated: true },
  ]);
  const parent = await screen.findByRole('menuitem', { name: 'Más' });
  await fireEvent.pointerEnter(parent.parentElement as HTMLElement);
  expect(screen.getByRole('menu', { name: 'Más' })).toBeInTheDocument();
  expect(screen.getByText('Sección')).toBeInTheDocument();
  expect(screen.getByRole('menuitemcheckbox', { name: 'Otro' })).toHaveAttribute(
    'aria-checked',
    'false',
  );
  await fireEvent.pointerEnter(screen.getByRole('menuitem', { name: 'Suelto' }));
  expect(screen.queryByRole('menu', { name: 'Más' })).not.toBeInTheDocument();
  await fireEvent.click(parent);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Hijo' }));
  expect(onselect).toHaveBeenCalledOnce();
  expect(contextMenu.open).toBeNull();
  openContextMenu(new MouseEvent('contextmenu'), [{ label: 'Suelto' }]);
  await userEvent.click(await screen.findByRole('menuitem', { name: 'Suelto' }));
  expect(contextMenu.open).toBeNull();
});

test('a menu opened near the window edge stays inside it', async () => {
  render(ContextMenu);
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
    width: 200,
    height: 300,
  } as DOMRect);
  const at = { clientX: window.innerWidth - 10, clientY: window.innerHeight - 10 };
  openContextMenu(new MouseEvent('contextmenu', at), [{ label: 'Uno' }]);
  const menu = await screen.findByRole('menu');
  await vi.waitFor(() =>
    expect(menu.parentElement).toHaveStyle({
      left: `${window.innerWidth - 200}px`,
      top: `${window.innerHeight - 300}px`,
    }),
  );
  vi.restoreAllMocks();
});

test('a submenu that does not fit on the right opens to the left', async () => {
  render(ContextMenu);
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
    width: 200,
    height: 100,
    right: window.innerWidth + 50,
    bottom: window.innerHeight + 20,
  } as DOMRect);
  const items = [{ label: 'Vista previa', children: [{ label: 'Proyector' }] }];
  openContextMenu(new MouseEvent('contextmenu', { clientX: 0, clientY: 0 }), items);
  await userEvent.hover(await screen.findByRole('menuitem', { name: 'Vista previa' }));
  const submenu = screen.getByRole('menu', { name: 'Vista previa' });
  expect(submenu).toHaveClass('flip');
  expect(submenu.style.top).toBe('-20px');
  vi.restoreAllMocks();
});
