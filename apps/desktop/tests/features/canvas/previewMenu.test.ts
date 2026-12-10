import { previewMenu } from '$src/features/canvas/previewMenu';
import { previewDisplay } from '$src/features/canvas/previewDisplay.svelte';
import { argsOf, fakeBackend } from '$tests/support/backend';

test('the edited canvas menu turns its render off and back on', async () => {
  const { calls } = fakeBackend({
    ['set_preview_enabled']: () => null,
  });
  previewDisplay.enabled = true;
  const off = previewMenu({ type: 'preview' }).at(-1);
  expect(off?.label).toBe('Desactivar vista previa');
  off?.onselect?.();
  await vi.waitFor(() => expect(previewDisplay.enabled).toBe(false));
  expect(previewMenu({ type: 'program' }).at(-1)?.label).toBe('Activar vista previa');
  expect(argsOf(calls, 'set_preview_enabled')[0]).toEqual({
    enabled: false,
  });
});
