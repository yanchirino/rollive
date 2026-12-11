import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import FeaturedGroup from '$src/features/settings/general/FeaturedGroup.svelte';
import { typeInto } from '$tests/support/typeInto';

test('featured messages last a set time or until removed', async () => {
  const props = $state({ prefs: { seconds: 10, untilRemoved: false } });
  render(FeaturedGroup, { props });
  await typeInto('Duración', '900');
  expect(props.prefs.seconds).toBe(600);
  await userEvent.click(screen.getByRole('switch', { name: 'Hasta quitarlo' }));
  expect(props.prefs.untilRemoved).toBe(true);
  expect(screen.getByLabelText('Duración')).toBeDisabled();
});
