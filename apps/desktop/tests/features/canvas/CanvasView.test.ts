import { render, screen } from '@testing-library/svelte';
import CanvasView from '$src/features/canvas/CanvasView.svelte';
import { previewDisplay, setPreviewEnabled } from '$src/features/canvas/previewDisplay.svelte';
import { argsOf, fakeBackend } from '$tests/support/backend';

test('the program light turns red only while on air', async () => {
  const { container, rerender } = render(CanvasView, { label: 'Programa', tone: 'program' });
  expect(screen.getByText('Programa')).toBeInTheDocument();
  expect(container.querySelector('.dot.on-air')).toBeNull();
  await rerender({ label: 'Programa', tone: 'program', onAir: true });
  expect(container.querySelector('.dot.on-air')).not.toBeNull();
});

test('a disabled view shows a placeholder instead of its picture', async () => {
  const { calls } = fakeBackend({
    ['set_preview_enabled']: () => null,
  });
  const { container } = render(CanvasView, {
    label: 'Vista previa',
    tone: 'preview',
    disabled: true,
  });
  expect(screen.getByText('Vista previa desactivada')).toBeInTheDocument();
  expect(container.querySelector('.frame.off')).not.toBeNull();
  await setPreviewEnabled(false);
  expect(previewDisplay.enabled).toBe(false);
  await setPreviewEnabled(true);
  expect(previewDisplay.enabled).toBe(true);
  expect(argsOf(calls, 'set_preview_enabled')).toHaveLength(2);
});
