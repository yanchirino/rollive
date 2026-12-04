import { createRawSnippet } from 'svelte';

export const text = (value: string) =>
  createRawSnippet(() => ({ render: () => `<span>${value}</span>` }));
