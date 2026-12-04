export interface PaintedRect {
  style: string | object;
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Minimal 2D context recording what is painted; jsdom has no canvas. */
export function fakeCanvasContext() {
  const rects: PaintedRect[] = [];
  const stops: [number, string][] = [];
  const gradient = { addColorStop: (offset: number, color: string) => stops.push([offset, color]) };
  const context = {
    fillStyle: '' as string | object,
    clearRect: vi.fn(),
    setTransform: vi.fn(),
    createLinearGradient: () => gradient,
    fillRect(x: number, y: number, width: number, height: number) {
      rects.push({ style: context.fillStyle, x, y, width, height });
    },
  };
  return { context, rects, stops, gradient };
}

export const asContext = (fake: object) => fake as unknown as CanvasRenderingContext2D;
