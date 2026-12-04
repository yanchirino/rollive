import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import Field from '$src/shared/ui/Field.svelte';

test('edits value', async () => {
  render(Field, { value: '', label: 'Server', mono: true });
  const input = screen.getByRole('textbox', { name: 'Server' });
  await userEvent.type(input, 'rtmp');
  expect(input).toHaveValue('rtmp');
  expect(input).toHaveClass('mono');
});
