import { render, screen } from '@testing-library/svelte';
import CanvasView from '$src/features/canvas/CanvasView.svelte';
import { previewDisplay, setPreviewEnabled } from '$src/features/canvas/previewDisplay.svelte';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, fakeBackend } from '$tests/support/backend';

test('program turns red only while on air', async () => {
  const { container, rerender } = render(CanvasView, { label: 'Programa', tone: 'program' });
  expect(screen.getByText('Programa')).toBeInTheDocument();
  expect(container.querySelector('.frame.on-air')).toBeNull();
  await rerender({ label: 'Programa', tone: 'program', onAir: true });
  expect(container.querySelector('.frame.on-air')).not.toBeNull();
});

test('a disabled view shows a placeholder instead of its picture', async () => {
  const { calls } = fakeBackend({
    [Command.SetPreviewEnabled]: () => null,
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
  expect(argsOf(calls, Command.SetPreviewEnabled)).toHaveLength(2);
});
