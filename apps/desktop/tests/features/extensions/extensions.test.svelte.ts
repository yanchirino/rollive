import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ExtensionFields from '$src/features/extensions/ExtensionFields.svelte';
import { defaultProperties } from '$src/features/extensions/defaultProperties';
import {
  enabledExtensions,
  findExtension,
  installed,
  loadExtensions,
} from '$src/features/extensions/extensionsStore.svelte';
import { takesExtensionFilters } from '$src/features/extensions/takesExtensionFilters';
import { prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';
import { GRADIENT, INVERT } from '$tests/support/manifests';

test('the store lists installed extensions and leaves out disabled ones', async () => {
  fakeBackend({ [Command.Extensions]: () => [GRADIENT, INVERT] });
  await loadExtensions();
  expect(installed.list).toHaveLength(2);
  expect(findExtension('rollive.invert')).toEqual(INVERT);
  prefs.value = { ...DEFAULT_PREFS, disabledExtensions: ['rollive.invert'] };
  expect(enabledExtensions('filter')).toEqual([]);
  expect(enabledExtensions('source')).toEqual([GRADIENT]);
  prefs.value = null;
  expect(enabledExtensions('filter')).toEqual([INVERT]);
});

test('defaults and filter support follow the manifest and the source kind', () => {
  expect(defaultProperties(GRADIENT)).toEqual({
    from: 0x2563ebff,
    speed: 0.25,
    vertical: 0,
    shape: 1,
  });
  expect(takesExtensionFilters({ type: 'remoteGuest', slot: 1, followsGuest: true })).toBe(true);
  expect(takesExtensionFilters({ type: 'scene', scene: 's' })).toBe(false);
});

test('manifest properties render as generic fields', async () => {
  const onchange = vi.fn();
  render(ExtensionFields, { manifest: GRADIENT, properties: { speed: 1 }, onchange });
  const slider = screen.getByRole('slider', { name: 'Velocidad' });
  expect(screen.getByText('1.00')).toBeInTheDocument();
  fireEvent.change(slider, { target: { value: '0.5' } });
  expect(onchange).toHaveBeenLastCalledWith({ speed: 0.5 });
  await userEvent.click(screen.getByRole('switch', { name: 'Vertical' }));
  expect(onchange).toHaveBeenLastCalledWith({ speed: 1, vertical: 1 });
  await userEvent.selectOptions(screen.getByLabelText('Forma'), 'A');
  expect(onchange).toHaveBeenLastCalledWith({ speed: 1, shape: 0 });
  const color = screen.getByLabelText('Color inicial');
  fireEvent.input(color, { target: { value: '#ff0000' } });
  fireEvent.change(color);
  expect(onchange).toHaveBeenLastCalledWith({ speed: 1, from: 0xff0000ff });
});
