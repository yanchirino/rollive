import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import CanvasView from '$src/features/canvas/CanvasView.svelte';
import ZoomSelect from '$src/features/canvas/zoom/ZoomSelect.svelte';
import { LAYER_CLIP } from '$src/shared/ui/layerMarks';
import { previewZoom, setZoom, zoomView } from '$src/features/canvas/zoom/previewZoom.svelte';
import { zoomShortcut } from '$src/features/canvas/zoom/zoomShortcut';
import ZoomButtons from '$src/features/canvas/zoom/ZoomButtons.svelte';
import { StudioCanvas } from '$src/features/studio/StudioCanvas';
import { stepZoom } from '$src/features/canvas/zoom/stepZoom';
import { zoomScale } from '$src/features/canvas/zoom/zoomScale';
import { ZoomMode } from '$src/features/canvas/zoom/ZoomMode';

const canvas = { width: 1920, height: 1080 };
const view = StudioCanvas.Main;
const zoomed = previewZoom[view];
const output = { width: 1280, height: 720 };

afterEach(() => setZoom(view, ZoomMode.Fit));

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
  expect(stepZoom(4, true)).toBe(400);
  expect(stepZoom(0.1, false)).toBe(10);
});

function mount() {
  render(ZoomSelect);
  const rendered = render(CanvasView, {
    label: 'Programa',
    tone: 'program',
    zoom: { view, canvas, output },
  });
  const frame = () => rendered.container.querySelector('.frame') as HTMLElement;
  const viewport = () => rendered.container.querySelector('.viewport') as HTMLElement;
  return { frame, viewport };
}

test('a fixed scale sizes the canvas in device pixels inside a clipping viewport', async () => {
  const { frame, viewport } = mount();
  expect(frame().style.width).toBe('');
  await userEvent.selectOptions(screen.getByLabelText('Escala de vista'), 'Lienzo · 100 %');
  expect(zoomed.choice).toBe(ZoomMode.Canvas);
  expect(frame().style.width).toBe('1920px');
  expect(viewport()).toHaveClass('zoomed');
  expect(viewport().hasAttribute(LAYER_CLIP)).toBe(true);
  await userEvent.selectOptions(screen.getByLabelText('Escala de vista'), '50 %');
  expect(frame().style.width).toBe('960px');
});

test('holding space over the view zooms with the wheel and pans by dragging', async () => {
  const { frame, viewport } = mount();
  await fireEvent.keyDown(window, { key: ' ' });
  expect(zoomed.panning).toBe(false);
  setZoom(view, 100);
  await fireEvent.pointerEnter(viewport());
  const space = new KeyboardEvent('keydown', { key: ' ', cancelable: true, bubbles: true });
  document.body.dispatchEvent(space);
  expect(space.defaultPrevented).toBe(true);
  expect(zoomed.panning).toBe(true);
  await fireEvent.wheel(viewport(), { deltaY: -1 });
  expect(zoomed.choice).toBe(150);
  await fireEvent.wheel(viewport(), { deltaY: 1 });
  expect(zoomed.choice).toBe(100);
  await fireEvent.pointerDown(viewport(), { clientX: 10, clientY: 10 });
  await fireEvent.pointerMove(window, { clientX: 40, clientY: 30 });
  await fireEvent.pointerUp(window);
  expect(zoomed.pan).toEqual({ x: 30, y: 20 });
  expect(frame().style.left).toBe('-930px');
  await fireEvent.keyUp(window, { key: ' ' });
  expect(zoomed.panning).toBe(false);
  await fireEvent.wheel(viewport(), { deltaX: 5, deltaY: 10 });
  expect(zoomed.choice).toBe(100);
  expect(zoomed.pan).toEqual({ x: 25, y: 10 });
  await fireEvent.pointerLeave(viewport());
});

test('magnifying keeps what is under the pointer still', () => {
  setZoom(view, 100);
  zoomed.scale = 1;
  zoomed.pan = { x: 20, y: -10 };
  zoomView(view, 200, { x: 120, y: 40 });
  // The point 100 px right and 50 px below the canvas centre is now twice as far from it.
  expect(zoomed.pan).toEqual({ x: 120 - 200, y: 40 - 100 });
  expect(zoomed.choice).toBe(200);
});

test('pinching magnifies the view smoothly and only the view of its canvas', async () => {
  const { viewport } = mount();
  setZoom(view, 100);
  await fireEvent.wheel(viewport(), { deltaY: -10, ctrlKey: true });
  expect(zoomed.choice).toBeCloseTo(100 * Math.exp(0.1));
  expect(screen.getByRole('option', { name: '111 %' })).toBeInTheDocument();
  expect(previewZoom[StudioCanvas.Vertical].choice).toBe(ZoomMode.Fit);
});

test('the middle button drags a magnified view', async () => {
  const { viewport } = mount();
  setZoom(view, 100);
  await fireEvent.pointerDown(viewport(), { button: 1, clientX: 0, clientY: 0 });
  await fireEvent.pointerMove(window, { clientX: 12, clientY: 7 });
  await fireEvent.pointerUp(window);
  expect(zoomed.pan).toEqual({ x: 12, y: 7 });
});

test('Ctrl with + − 0 steps through the levels and fits', () => {
  const press = (key: string, ctrlKey = true) =>
    zoomShortcut(new KeyboardEvent('keydown', { key, ctrlKey }), view);
  zoomed.scale = 1;
  expect(press('+')).toBe(true);
  expect(zoomed.choice).toBe(150);
  expect(press('-')).toBe(true);
  expect(zoomed.choice).toBe(75);
  expect(press('0')).toBe(true);
  expect(zoomed.choice).toBe(ZoomMode.Fit);
  expect(press('+', false)).toBe(false);
  expect(press('a')).toBe(false);
});

test('the buttons zoom in and out, show 100 % and fit', async () => {
  zoomed.scale = 0.58;
  render(ZoomButtons, { canvas: view });
  await userEvent.click(screen.getByRole('button', { name: 'Acercar' }));
  expect(zoomed.choice).toBe(75);
  await userEvent.click(screen.getByRole('button', { name: 'Alejar' }));
  expect(zoomed.choice).toBe(50);
  await userEvent.click(screen.getByRole('button', { name: 'Ver al 100 %' }));
  expect(zoomed.choice).toBe(100);
  await userEvent.click(screen.getByRole('button', { name: 'Ajustar' }));
  expect(zoomed.choice).toBe(ZoomMode.Fit);
});
