import { defineConfig } from 'vitest/config';
import { fileURLToPath } from 'node:url';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  base: './',
  resolve: {
    alias: {
      $src: fileURLToPath(new URL('./src', import.meta.url)),
      $tests: fileURLToPath(new URL('./tests', import.meta.url)),
      $tokens: fileURLToPath(new URL('../desktop/src/shared/ui/tokens.css', import.meta.url)),
      $ui: fileURLToPath(new URL('../desktop/src/shared/ui', import.meta.url)),
    },
    conditions: process.env.VITEST ? ['browser'] : undefined,
  },
  test: {
    environment: 'jsdom',
    globals: true,
    include: ['tests/**/*.test.ts'],
    setupFiles: ['./tests/setup.ts'],
    coverage: {
      provider: 'v8',
      include: ['src/**/*.{ts,svelte}'],
      exclude: ['src/main.ts', 'src/bindings/**', 'src/**/*.d.ts'],
      thresholds: { lines: 85 },
    },
  },
});
