import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import Button from '$src/shared/ui/Button.svelte';
import { text } from '$tests/support/textSnippet';

test('applies variant and fires click', async () => {
  const onclick = vi.fn();
  render(Button, { variant: 'primary', onclick, children: text('Go') });
  const button = screen.getByRole('button', { name: 'Go' });
  expect(button).toHaveClass('primary');
  await userEvent.click(button);
  expect(onclick).toHaveBeenCalledOnce();
});

test('disabled does not fire', async () => {
  const onclick = vi.fn();
  render(Button, { disabled: true, onclick, children: text('No') });
  await userEvent.click(screen.getByRole('button'));
  expect(onclick).not.toHaveBeenCalled();
});
