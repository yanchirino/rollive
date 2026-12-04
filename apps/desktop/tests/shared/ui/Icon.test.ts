import { render } from '@testing-library/svelte';
import { Mic } from '@lucide/svelte';
import Icon from '$src/shared/ui/Icon.svelte';

test('renders the svg at its size', () => {
  const { container } = render(Icon, { icon: Mic, size: 20 });
  expect(container.querySelector('svg')).toHaveAttribute('width', '20');
});
