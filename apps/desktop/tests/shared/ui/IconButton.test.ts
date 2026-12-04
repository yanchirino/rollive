import { render, screen } from '@testing-library/svelte';
import { LayoutGrid } from '@lucide/svelte';
import IconButton from '$src/shared/ui/IconButton.svelte';
import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';

test('icon button tooltip shows the name and what it does', () => {
  render(IconButton, {
    icon: LayoutGrid,
    label: 'Multivista',
    hint: 'Todas las escenas',
    placement: TooltipPlacement.Below,
  });
  const tip = screen.getByRole('tooltip', { hidden: true });
  expect(tip).toHaveClass('below');
  expect(tip).toHaveTextContent('MultivistaTodas las escenas');
});
