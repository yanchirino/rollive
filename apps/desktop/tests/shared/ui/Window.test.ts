import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import Window from '$src/shared/ui/Window.svelte';
import { text } from '$tests/support/textSnippet';

test('closes on Escape and renders footer', async () => {
  const onclose = vi.fn();
  render(Window, { title: 'Ajustes', onclose, children: text('body'), footer: text('foot') });
  expect(screen.getByRole('dialog', { name: 'Ajustes' })).toBeInTheDocument();
  expect(screen.getByText('foot')).toBeInTheDocument();
  await userEvent.keyboard('{Escape}');
  expect(onclose).toHaveBeenCalledOnce();
});
