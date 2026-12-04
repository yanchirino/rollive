import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import Segmented from '$src/shared/ui/Segmented.svelte';

test('selects option', async () => {
  const onchange = vi.fn();
  const options = [
    { value: 'cbr', label: 'CBR' },
    { value: 'cqp', label: 'CQP' },
  ] as const;
  render(Segmented, { options, value: 'cbr', label: 'Rate', onchange });
  await userEvent.click(screen.getByRole('radio', { name: 'CQP' }));
  expect(screen.getByRole('radio', { name: 'CQP' })).toHaveAttribute('aria-checked', 'true');
  expect(onchange).toHaveBeenCalledWith('cqp');
});
