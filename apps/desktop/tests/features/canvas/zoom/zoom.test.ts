import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import CanvasView from '$src/features/canvas/CanvasView.svelte';
import ZoomSelect from '$src/features/canvas/zoom/ZoomSelect.svelte';
import { LAYER_CLIP } from '$src/shared/ui/layerMarks';
import { previewZoom, setZoom } from '$src/features/canvas/zoom/previewZoom.svelte';
import { stepZoom } from '$src/features/canvas/zoom/stepZoom';
import { zoomScale } from '$src/features/canvas/zoom/zoomScale';
import { ZoomMode } from '$src/features/canvas/zoom/ZoomMode';

const canvas = { width: 1920, height: 1080 };
const output = { width: 1280, height: 720 };

afterEach(() => setZoom(ZoomMode.Fit));

test('each mode maps canvas pixels to device pixels', () => {
  expect(zoomScale(ZoomMode.Fit, canvas, output)).toBeNull();
  expect(zoomScale(ZoomMode.Canvas, canvas, output)).toBe(1);
  expect(zoomScale(ZoomMode.Output, canvas, output)).toBeCloseTo(2 / 3);
  expect(zoomScale(150, canvas, output)).toBe(1.5);
});

test('wheel steps move between the fixed levels and stop at the ends', () => {
  expect(stepZoom(1, true)).toBe(150);
  expect(stepZoom(1, false)).toBe(75);
  expect(stepZoom(2 / 3, true)).toBe(75);
  expect(stepZoom(2, true)).toBe(200);
  expect(stepZoom(0.25, false)).toBe(25);
});

function mount() {
  render(ZoomSelect);
  const view = render(CanvasView, { label: 'Programa', tone: 'program', zoom: { canvas, output } });
  const frame = () => view.container.querySelector('.frame') as HTMLElement;
  const viewport = () => view.container.querySelector('.viewport') as HTMLElement;
  return { frame, viewport };
}

test('a fixed scale sizes the canvas in device pixels inside a clipping viewport', async () => {
  const { frame, viewport } = mount();
  expect(frame().style.width).toBe('');
  await userEvent.selectOptions(screen.getByLabelText('Escala de vista'), 'Lienzo · 100 %');
  expect(previewZoom.choice).toBe(ZoomMode.Canvas);
  expect(frame().style.width).toBe('1920px');
  expect(viewport()).toHaveClass('zoomed');
  expect(viewport().hasAttribute(LAYER_CLIP)).toBe(true);
  await userEvent.selectOptions(screen.getByLabelText('Escala de vista'), '50 %');
  expect(frame().style.width).toBe('960px');
});

test('holding space over the view zooms with the wheel and pans by dragging', async () => {
  const { frame, viewport } = mount();
  await fireEvent.keyDown(window, { key: ' ' });
  expect(previewZoom.panning).toBe(false);
  setZoom(100);
  await fireEvent.pointerEnter(viewport());
  const space = new KeyboardEvent('keydown', { key: ' ', cancelable: true, bubbles: true });
  document.body.dispatchEvent(space);
  expect(space.defaultPrevented).toBe(true);
  expect(previewZoom.panning).toBe(true);
  await fireEvent.wheel(viewport(), { deltaY: -1 });
  expect(previewZoom.choice).toBe(150);
  await fireEvent.wheel(viewport(), { deltaY: 1 });
  expect(previewZoom.choice).toBe(100);
  await fireEvent.pointerDown(viewport(), { clientX: 10, clientY: 10 });
  await fireEvent.pointerMove(window, { clientX: 40, clientY: 30 });
  await fireEvent.pointerUp(window);
  expect(previewZoom.pan).toEqual({ x: 30, y: 20 });
  expect(frame().style.left).toBe('-930px');
  await fireEvent.keyUp(window, { key: ' ' });
  expect(previewZoom.panning).toBe(false);
  await fireEvent.wheel(viewport(), { deltaY: -1 });
  expect(previewZoom.choice).toBe(100);
  await fireEvent.pointerLeave(viewport());
});
