import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ReplayTab from '$src/features/settings/output/ReplayTab.svelte';
import { setup } from '$tests/support/fixtures';
import { typeInto } from '$tests/support/typeInto';

test('the replay keeps a length, a memory limit and its file affixes', async () => {
  const props = $state({ replay: setup('A').recording.replay });
  render(ReplayTab, { props });
  await typeInto('Duración', '100000');
  await typeInto('Tamaño máximo', '1024');
  await userEvent.clear(screen.getByLabelText('Prefijo de archivo'));
  await userEvent.type(screen.getByLabelText('Prefijo de archivo'), 'Clip');
  await userEvent.type(screen.getByLabelText('Sufijo de archivo'), 'final');
  expect(props.replay).toMatchObject({
    seconds: 21600,
    megabytes: 1024,
    prefix: 'Clip',
    suffix: 'final',
  });
});
