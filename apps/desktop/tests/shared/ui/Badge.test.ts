import { render, screen } from '@testing-library/svelte';
import Badge from '$src/shared/ui/Badge.svelte';
import { text } from '$tests/support/textSnippet';

test('renders its tone', () => {
  render(Badge, { tone: 'live', children: text('Live') });
  expect(screen.getByText('Live').parentElement).toHaveClass('live');
});
