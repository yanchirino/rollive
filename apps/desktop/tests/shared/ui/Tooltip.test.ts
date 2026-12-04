import { fireEvent, render, screen } from '@testing-library/svelte';
import Tooltip from '$src/shared/ui/Tooltip.svelte';
import { text } from '$tests/support/textSnippet';

test('exposes its text', () => {
  render(Tooltip, { text: 'Setups', children: text('icon') });
  expect(screen.getByRole('tooltip', { hidden: true })).toHaveTextContent('Setups');
});

test('shows on hover and hides when the pointer leaves', async () => {
  render(Tooltip, { text: 'Setups', children: text('icon') });
  const tip = screen.getByRole('tooltip', { hidden: true });
  const anchor = tip.parentElement as HTMLElement;
  await fireEvent.pointerEnter(anchor);
  await vi.waitFor(() => expect(tip).toHaveClass('shown'));
  await fireEvent.pointerLeave(anchor);
  expect(tip).not.toHaveClass('shown');
});
