import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SourcesPanel from '$src/features/sources/SourcesPanel.svelte';
import { select } from '$src/features/transform/selection.svelte';
import { at } from '$tests/support/at';
import { contentSetup } from '$tests/support/contentSetup';

const canvas = { width: 1920, height: 1080 };

afterEach(() => select('', []));

test('selecting one playable source shows its playback strip', async () => {
  const setup = contentSetup();
  render(SourcesPanel, {
    scene: at(setup.scenes.scenes, 0),
    collection: setup.scenes,
    canvas,
    onadd: vi.fn(),
  });
  expect(screen.queryByRole('group', { name: 'Reproducción' })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Intro' }));
  const strip = screen.getByRole('group', { name: 'Reproducción' });
  expect(strip).toHaveTextContent('00:00 / --:--');
  expect(screen.getByRole('slider', { name: 'Posición' })).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Diapositivas' }));
  expect(screen.getByRole('group', { name: 'Reproducción' })).toHaveTextContent(
    'Diapositiva 0 / 0',
  );
  expect(screen.getByRole('button', { name: 'Diapositiva siguiente' })).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Alertas' }));
  expect(screen.queryByRole('group', { name: 'Reproducción' })).not.toBeInTheDocument();
});
