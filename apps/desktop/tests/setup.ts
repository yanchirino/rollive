import '@testing-library/jest-dom/vitest';
import { fakeBackend } from './support/backend';

// Components report native layers on mount; every test gets a backend that accepts them.
beforeEach(() => {
  fakeBackend({});
});

class ResizeObserverStub {
  observe(): void {}
  unobserve(): void {}
  disconnect(): void {}
}
globalThis.ResizeObserver ??= ResizeObserverStub as unknown as typeof ResizeObserver;

// jsdom ignores stylesheets for custom properties, so tokens are applied inline from the source.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const tokens = readFileSync(resolve(process.cwd(), 'src/shared/ui/tokens.css'), 'utf8');

for (const [, name, value] of tokens.matchAll(/(--[\w-]+):\s*([^;]+);/g)) {
  if (name && value) document.documentElement.style.setProperty(name, value.trim());
}
