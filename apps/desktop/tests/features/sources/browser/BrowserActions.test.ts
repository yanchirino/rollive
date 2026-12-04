import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SettingsTab from '$src/features/sources/properties/SettingsTab.svelte';
import type { BrowserEvent } from '$src/shared/bindings/BrowserEvent';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { contentSetup } from '$tests/support/contentSetup';

function renderPage() {
  const { calls } = fakeBackend({
    [Command.BrowserRefresh]: () => null,
    [Command.BrowserInteract]: () => null,
  });
  const source = at(
    contentSetup().scenes.sources.filter((s) => s.id === 'page'),
    0,
  );
  render(SettingsTab, { source, scenes: [] });
  const sent = (command: Command) => argsOf(calls, command);
  return { sent };
}

test('the page cache refreshes on demand', async () => {
  const { sent } = renderPage();
  const refresh = screen.getByRole('button', { name: 'Refrescar caché de la página actual' });
  await vi.waitFor(() => expect(refresh).toBeEnabled());
  await userEvent.click(refresh);
  expect(sent(Command.BrowserRefresh)).toEqual([{ source: 'page' }]);
});

test('«Interactuar» forwards pointer and keys in page pixels and Escape closes only it', async () => {
  const { sent } = renderPage();
  const open = screen.getByRole('button', { name: 'Interactuar' });
  await vi.waitFor(() => expect(open).toBeEnabled());
  await userEvent.click(open);
  expect(screen.getByRole('dialog', { name: 'Interactuar · Alertas' })).toBeInTheDocument();
  const surface = screen.getByRole('button', { name: 'Alertas' });
  surface.getBoundingClientRect = () => new DOMRect(0, 0, 400, 300);
  await fireEvent.mouseMove(surface, { clientX: 200, clientY: 150 });
  await fireEvent.mouseDown(surface, { clientX: 200, clientY: 150, button: 0, detail: 1 });
  await fireEvent.mouseUp(surface, { clientX: 200, clientY: 150, button: 0, detail: 1 });
  await fireEvent.wheel(surface, { clientX: 0, clientY: 0, deltaY: 100 });
  await fireEvent.mouseLeave(surface, { clientX: 0, clientY: 0 });
  await fireEvent.contextMenu(surface);
  await fireEvent.keyDown(surface, { key: 'x', keyCode: 88 });
  await fireEvent.keyUp(surface, { key: 'x', keyCode: 88 });
  const events = sent(Command.BrowserInteract).map((args) => args.event as BrowserEvent);
  expect(events.map((e) => e.type)).toEqual([
    'mouseMove',
    'mouseButton',
    'mouseButton',
    'mouseWheel',
    'mouseMove',
    'key',
    'key',
    'key',
  ]);
  expect(events[0]).toMatchObject({ x: 400, y: 300 });
  await fireEvent.keyDown(surface, { key: 'Escape' });
  expect(screen.queryByRole('dialog', { name: 'Interactuar · Alertas' })).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Interactuar' })).toBeInTheDocument();
});
