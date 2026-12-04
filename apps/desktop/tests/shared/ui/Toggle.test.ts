import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import Toggle from '$src/shared/ui/Toggle.svelte';

test('flips state and notifies', async () => {
  const onchange = vi.fn();
  render(Toggle, { checked: false, label: 'Mute', onchange });
  const sw = screen.getByRole('switch', { name: 'Mute' });
  await userEvent.click(sw);
  expect(sw).toHaveAttribute('aria-checked', 'true');
  expect(onchange).toHaveBeenCalledWith(true);
});
