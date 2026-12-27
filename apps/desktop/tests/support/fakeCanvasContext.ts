export interface PaintedRect {
  style: string | object;
  x: number;
  y: number;
  width: number;
  height: number;
  alpha: number;
}

/** Minimal 2D context recording what is painted; jsdom has no canvas. */
export function fakeCanvasContext() {
  const rects: PaintedRect[] = [];
  const context = {
    fillStyle: '' as string | object,
    globalAlpha: 1,
    clearRect: vi.fn(),
    setTransform: vi.fn(),
    fillRect(x: number, y: number, width: number, height: number) {
      rects.push({ style: context.fillStyle, x, y, width, height, alpha: context.globalAlpha });
    },
  };
  return { context, rects };
}

export const asContext = (fake: object) => fake as unknown as CanvasRenderingContext2D;
