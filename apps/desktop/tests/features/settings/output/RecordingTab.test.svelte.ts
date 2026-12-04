import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import RecordingTab from '$src/features/settings/output/RecordingTab.svelte';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';
import { setup } from '$tests/support/fixtures';

test('container, quality, split, file name and spaces are recording settings', async () => {
  fakeBackend({
    [Command.RecordingsStorage]: () => ({ freeBytes: 0, totalBytes: 0 }),
  });
  const base = setup('A');
  const props = $state({ recording: base.recording, stream: base.stream });
  render(RecordingTab, { props });
  expect(screen.getByLabelText('Codificador de vídeo')).toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText('Calidad'), 'sameAsStream');
  expect(screen.queryByLabelText('Codificador de vídeo')).not.toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText('Contenedor'), 'mpegTs');
  await userEvent.click(screen.getByRole('radio', { name: 'Tamaño' }));
  expect(props.recording.splitMegabytes).toBe(2048);
  await userEvent.click(screen.getByRole('radio', { name: 'No' }));
  const name = screen.getByLabelText('Nombre de archivo');
  await userEvent.clear(name);
  await userEvent.type(name, 'Clase ');
  await userEvent.click(screen.getByRole('button', { name: '%CRES' }));
  await userEvent.click(screen.getByRole('switch', { name: 'Permitir espacios' }));
  expect(props.recording).toMatchObject({
    quality: 'sameAsStream',
    container: 'mpegTs',
    splitMinutes: 0,
    splitMegabytes: 0,
    filenameFormat: 'Clase %CRES',
    allowSpaces: false,
  });
  expect(screen.getByText(/2.5 GB por hora/)).toBeInTheDocument();
});
