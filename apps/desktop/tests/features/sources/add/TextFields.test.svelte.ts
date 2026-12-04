import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { TEXT_DEFAULTS } from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';
import TextFields from '$src/features/sources/add/TextFields.svelte';
import type { TextSettings } from '$src/shared/bindings/TextSettings';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';
import { typeInto } from '$tests/support/typeInto';

function renderFields(text: Partial<TextSettings> = {}) {
  fakeBackend({
    [Command.ListFonts]: () => [
      { name: 'Arial', styles: ['Regular', 'Bold'] },
      { name: 'Mono', styles: ['Light'] },
    ],
    [PluginCommand.DialogOpen]: () => '/chat.txt',
  });
  const props = $state({ text: { ...structuredClone(TEXT_DEFAULTS), ...text } });
  render(TextFields, { props });
  return props;
}

test('fonts come from the system and keep a style the family has', async () => {
  const props = renderFields();
  expect(screen.getByLabelText('Fuente')).toHaveValue('');
  await screen.findByRole('option', { name: 'Arial' });
  await userEvent.selectOptions(screen.getByLabelText('Fuente'), 'Arial');
  await userEvent.selectOptions(screen.getByLabelText('Estilo'), 'Bold');
  expect(props.text.font).toMatchObject({ face: 'Arial', style: 'Bold' });
  await userEvent.selectOptions(screen.getByLabelText('Fuente'), 'Mono');
  expect(props.text.font.style).toBe('Light');
});

test('a saved font that is not installed stays listed', async () => {
  renderFields({ font: { face: 'Gone', style: 'Heavy', size: 40 } });
  expect(await screen.findByRole('option', { name: 'Gone' })).toBeInTheDocument();
  expect(screen.getByRole('option', { name: 'Heavy' })).toBeInTheDocument();
});

test('text from a file can show only its last chat lines', async () => {
  const props = renderFields();
  await userEvent.click(screen.getByRole('radio', { name: 'Leer desde archivo' }));
  await userEvent.click(screen.getByRole('button', { name: 'Examinar' }));
  expect(props.text.input).toEqual({ type: 'file', path: '/chat.txt' });
  expect(screen.queryByLabelText('Líneas')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('switch', { name: 'Modo registro de chat' }));
  await typeInto('Líneas', '5000');
  expect(props.text).toMatchObject({ logMode: true, logLines: 1000 });
  await userEvent.click(screen.getByRole('radio', { name: 'Leer desde archivo' }));
  await userEvent.click(screen.getByRole('radio', { name: 'Texto' }));
  expect(props.text).toMatchObject({ input: { type: 'manual', text: '' }, logMode: false });
});

test('effects, width and antialiasing are editable', async () => {
  const props = renderFields();
  for (const name of ['Contorno', 'Sombra', 'Ajuste de línea', 'Antialias']) {
    await userEvent.click(screen.getByRole('switch', { name }));
  }
  await typeInto('Ancho personalizado', '800');
  expect(props.text).toMatchObject({
    outline: true,
    dropShadow: true,
    wordWrap: true,
    antialiasing: false,
    customWidth: 800,
  });
});
