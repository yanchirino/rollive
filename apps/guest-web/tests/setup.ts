import '@testing-library/jest-dom/vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

// jsdom ignores stylesheets for custom properties, so tokens are applied inline from the source.
const tokens = readFileSync(resolve(process.cwd(), '../desktop/src/shared/ui/tokens.css'), 'utf8');
for (const [, name, value] of tokens.matchAll(/(--[\w-]+):\s*([^;]+);/g)) {
  if (name && value) document.documentElement.style.setProperty(name, value.trim());
}

// jsdom has no 2D canvas; the audio visualiser only needs these calls to exist.
HTMLCanvasElement.prototype.getContext = function () {
  return { clearRect() {}, fillRect() {}, fillStyle: '' };
} as unknown as typeof HTMLCanvasElement.prototype.getContext;

afterEach(() => {
  vi.useRealTimers();
});
